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
