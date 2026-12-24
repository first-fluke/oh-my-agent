/**
 * API Endpoint Template for Backend Agent (Node.js / NestJS)
 *
 * One endpoint with the Router -> Service -> Repository pattern, using NestJS,
 * Prisma, and Zod validation. These are several files: a comment with its path
 * starts each of them.
 */

// src/common/errors/app-error.ts
export type AppErrorCode =
  'unauthorized' | 'forbidden' | 'not_found' | 'conflict';

/** Services throw this, never HTTP exceptions. */
export class AppError extends Error {
  constructor(
    readonly code: AppErrorCode,
    message: string,
  ) {
    super(message);
  }
}

// src/common/filters/app-error.filter.ts
import {
  Catch,
  type ArgumentsHost,
  type ExceptionFilter,
} from '@nestjs/common';
import type { Response } from 'express';
import { AppError, type AppErrorCode } from '../errors/app-error.js';

const STATUS_BY_CODE: Record<AppErrorCode, number> = {
  unauthorized: 401,
  forbidden: 403,
  not_found: 404,
  conflict: 409,
};

// Register once in AppModule: { provide: APP_FILTER, useClass: AppErrorFilter }
@Catch(AppError)
export class AppErrorFilter implements ExceptionFilter {
  catch(error: AppError, host: ArgumentsHost): void {
    host
      .switchToHttp()
      .getResponse<Response>()
      .status(STATUS_BY_CODE[error.code])
      .json({ code: error.code, message: error.message });
  }
}

// src/modules/resources/dto/resource.dto.ts
import { z } from 'zod';

const ResourceFields = z.object({
  title: z.string().min(1, 'Title is required').max(200),
  description: z.string().max(1000).optional(),
  status: z.enum(['active', 'archived']),
});

// Defaults belong to creating only: `.partial()` keeps them, so an update would
// overwrite every field that the client left out.
export const CreateResourceSchema = ResourceFields.extend({
  status: ResourceFields.shape.status.default('active'),
});

export const UpdateResourceSchema = ResourceFields.partial();

export const ResourceQuerySchema = z.object({
  page: z.coerce.number().int().min(1).default(1),
  limit: z.coerce.number().int().min(1).max(100).default(20),
  search: z.string().optional(),
  status: ResourceFields.shape.status.optional(),
});

export type CreateResourceDto = z.infer<typeof CreateResourceSchema>;
export type UpdateResourceDto = z.infer<typeof UpdateResourceSchema>;
export type ResourceQueryDto = z.infer<typeof ResourceQuerySchema>;

// src/modules/resources/resources.repository.ts
import { Injectable } from '@nestjs/common';
import type { Prisma, Resource } from '../../generated/prisma/client.js';
import { PrismaService } from '../../prisma/prisma.service.js';
import type {
  CreateResourceDto,
  ResourceQueryDto,
  UpdateResourceDto,
} from './dto/resource.dto.js';

export interface PaginatedResult<T> {
  items: T[];
  total: number;
  page: number;
  limit: number;
  totalPages: number;
}

@Injectable()
export class ResourcesRepository {
  constructor(private readonly prisma: PrismaService) {}

  async findPaginated(
    userId: string,
    { page, limit, search, status }: ResourceQueryDto,
  ): Promise<PaginatedResult<Resource>> {
    const where: Prisma.ResourceWhereInput = {
      userId,
      deletedAt: null,
      ...(status && { status }),
      ...(search && { title: { contains: search, mode: 'insensitive' } }),
    };

    // Page and count in one transaction
    const [items, total] = await this.prisma.$transaction([
      this.prisma.resource.findMany({
        where,
        skip: (page - 1) * limit,
        take: limit,
        // The id settles the order of rows with the same time.
        orderBy: [{ createdAt: 'desc' }, { id: 'desc' }],
      }),
      this.prisma.resource.count({ where }),
    ]);

    return { items, total, page, limit, totalPages: Math.ceil(total / limit) };
  }

  async findOne(id: string, userId: string): Promise<Resource | null> {
    return this.prisma.resource.findFirst({
      where: { id, userId, deletedAt: null },
    });
  }

  async create(userId: string, data: CreateResourceDto): Promise<Resource> {
    return this.prisma.resource.create({
      data: { ...data, user: { connect: { id: userId } } },
    });
  }

  async update(id: string, data: UpdateResourceDto): Promise<Resource> {
    return this.prisma.resource.update({ where: { id }, data });
  }

  async softDelete(id: string): Promise<Resource> {
    return this.prisma.resource.update({
      where: { id },
      data: { deletedAt: new Date() },
    });
  }
}

// src/modules/resources/resources.service.ts
import { Injectable } from '@nestjs/common';
import { AppError } from '../../common/errors/app-error.js';
import type { Resource } from '../../generated/prisma/client.js';
import type {
  CreateResourceDto,
  ResourceQueryDto,
  UpdateResourceDto,
} from './dto/resource.dto.js';
import {
  ResourcesRepository,
  type PaginatedResult,
} from './resources.repository.js';

@Injectable()
export class ResourcesService {
  constructor(private readonly resourcesRepo: ResourcesRepository) {}

  async findAll(
    userId: string,
    query: ResourceQueryDto,
  ): Promise<PaginatedResult<Resource>> {
    return this.resourcesRepo.findPaginated(userId, query);
  }

  async findOne(id: string, userId: string): Promise<Resource> {
    const resource = await this.resourcesRepo.findOne(id, userId);
    // Domain errors only; AppErrorFilter maps them to HTTP
    if (!resource) throw new AppError('not_found', `Resource ${id} not found`);
    // Guard against cross-user access (belt-and-suspenders; repo already filters)
    if (resource.userId !== userId) {
      throw new AppError('forbidden', 'Access denied');
    }
    return resource;
  }

  async create(dto: CreateResourceDto, userId: string): Promise<Resource> {
    return this.resourcesRepo.create(userId, dto);
  }

  async update(
    id: string,
    dto: UpdateResourceDto,
    userId: string,
  ): Promise<Resource> {
    await this.findOne(id, userId); // ownership check
    return this.resourcesRepo.update(id, dto);
  }

  async remove(id: string, userId: string): Promise<void> {
    await this.findOne(id, userId); // ownership check
    await this.resourcesRepo.softDelete(id);
  }
}

// src/common/decorators/current-user.decorator.ts
import { createParamDecorator, type ExecutionContext } from '@nestjs/common';

/** What JwtAuthGuard reads from the token. */
export interface SignedInUser {
  id: string;
}

export const CurrentUser = createParamDecorator(
  (_data: unknown, context: ExecutionContext): SignedInUser =>
    context.switchToHttp().getRequest<{ user: SignedInUser }>().user,
);

// src/modules/resources/resources.controller.ts
import {
  Body,
  Controller,
  Delete,
  Get,
  HttpCode,
  HttpStatus,
  Param,
  ParseUUIDPipe,
  Patch,
  Post,
  Query,
  UseGuards,
} from '@nestjs/common';
import {
  CurrentUser,
  type SignedInUser,
} from '../../common/decorators/current-user.decorator.js';
import { JwtAuthGuard } from '../../common/guards/jwt-auth.guard.js';
import { ZodValidationPipe } from '../../common/pipes/zod-validation.pipe.js';
import type { Resource } from '../../generated/prisma/client.js';
import {
  CreateResourceSchema,
  ResourceQuerySchema,
  UpdateResourceSchema,
  type CreateResourceDto,
  type ResourceQueryDto,
  type UpdateResourceDto,
} from './dto/resource.dto.js';
import type { PaginatedResult } from './resources.repository.js';
import { ResourcesService } from './resources.service.js';

// Router layer: NO business logic here
@Controller('api/resources')
@UseGuards(JwtAuthGuard)
export class ResourcesController {
  constructor(private readonly resourcesService: ResourcesService) {}

  /** GET /api/resources?page=1&limit=20&search=foo&status=active */
  @Get()
  findAll(
    @Query(new ZodValidationPipe(ResourceQuerySchema)) query: ResourceQueryDto,
    @CurrentUser() user: SignedInUser,
  ): Promise<PaginatedResult<Resource>> {
    return this.resourcesService.findAll(user.id, query);
  }

  @Get(':id')
  findOne(
    @Param('id', ParseUUIDPipe) id: string,
    @CurrentUser() user: SignedInUser,
  ): Promise<Resource> {
    return this.resourcesService.findOne(id, user.id);
  }

  @Post()
  @HttpCode(HttpStatus.CREATED)
  create(
    @Body(new ZodValidationPipe(CreateResourceSchema)) dto: CreateResourceDto,
    @CurrentUser() user: SignedInUser,
  ): Promise<Resource> {
    return this.resourcesService.create(dto, user.id);
  }

  @Patch(':id')
  update(
    @Param('id', ParseUUIDPipe) id: string,
    @Body(new ZodValidationPipe(UpdateResourceSchema)) dto: UpdateResourceDto,
    @CurrentUser() user: SignedInUser,
  ): Promise<Resource> {
    return this.resourcesService.update(id, dto, user.id);
  }

  /** Soft delete */
  @Delete(':id')
  @HttpCode(HttpStatus.NO_CONTENT)
  remove(
    @Param('id', ParseUUIDPipe) id: string,
    @CurrentUser() user: SignedInUser,
  ): Promise<void> {
    return this.resourcesService.remove(id, user.id);
  }
}

// src/modules/resources/resources.module.ts
import { Module } from '@nestjs/common';
import { PrismaModule } from '../../prisma/prisma.module.js';
import { ResourcesController } from './resources.controller.js';
import { ResourcesRepository } from './resources.repository.js';
import { ResourcesService } from './resources.service.js';

@Module({
  imports: [PrismaModule],
  controllers: [ResourcesController],
  providers: [ResourcesService, ResourcesRepository],
  exports: [ResourcesService],
})
export class ResourcesModule {}

// src/common/pipes/zod-validation.pipe.ts
import { BadRequestException, type PipeTransform } from '@nestjs/common';
import { z, type ZodType } from 'zod';

export class ZodValidationPipe implements PipeTransform {
  constructor(private readonly schema: ZodType) {}

  transform(value: unknown): unknown {
    const result = this.schema.safeParse(value);
    if (!result.success) {
      throw new BadRequestException({
        message: 'Validation failed',
        errors: z.flattenError(result.error),
      });
    }
    return result.data;
  }
}
