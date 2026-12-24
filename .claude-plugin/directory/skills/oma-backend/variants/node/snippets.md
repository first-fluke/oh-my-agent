# Backend Agent - Code Snippets (Node.js / NestJS)

Copy-paste ready patterns. Use these as starting points, adapt to the specific task. Every file starts with a comment that names its path.

---

## 1. NestJS Controller with Auth Guard

```typescript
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
```

Rate limit for the sign-in route (`@nestjs/throttler`). Behind a proxy set `trust proxy`, or all clients share one limit; with several instances give `ThrottlerModule` a shared store (Redis).

```typescript
// src/auth/auth.controller.ts
import { Body, Controller, HttpCode, HttpStatus, Post } from '@nestjs/common';
import { Throttle } from '@nestjs/throttler';
import { ZodValidationPipe } from '../common/pipes/zod-validation.pipe.js';
import { AuthService } from './auth.service.js';
import { LoginSchema, type LoginDto } from './dto/login.dto.js';

@Controller('api/auth')
export class AuthController {
  constructor(private readonly authService: AuthService) {}

  @Post('login')
  @HttpCode(HttpStatus.OK)
  @Throttle({ default: { limit: 5, ttl: 60_000 } }) // five attempts a minute for one client
  login(
    @Body(new ZodValidationPipe(LoginSchema)) dto: LoginDto,
  ): Promise<{ accessToken: string }> {
    return this.authService.login(dto);
  }
}

// src/app.module.ts
import { Module } from '@nestjs/common';
import { APP_FILTER, APP_GUARD } from '@nestjs/core';
import { ThrottlerGuard, ThrottlerModule } from '@nestjs/throttler';
import { AuthModule } from './auth/auth.module.js';
import { AppErrorFilter } from './common/filters/app-error.filter.js';
import { ResourcesModule } from './modules/resources/resources.module.js';

@Module({
  imports: [
    ThrottlerModule.forRoot({ throttlers: [{ limit: 100, ttl: 60_000 }] }),
    AuthModule,
    ResourcesModule,
  ],
  providers: [
    { provide: APP_GUARD, useClass: ThrottlerGuard }, // `@Throttle` needs this guard
    { provide: APP_FILTER, useClass: AppErrorFilter },
  ],
})
export class AppModule {}
```

---

## 2. Zod Schema Validation

```typescript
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
```

---

## 3. Prisma Model Example

```prisma
// prisma/schema.prisma
generator client {
  provider     = "prisma-client"
  output       = "../src/generated/prisma"
  moduleFormat = "esm" // ES module project (default since NestJS 12); use "cjs" in a CommonJS project
}

datasource db {
  provider = "postgresql" // the connection URL lives in prisma.config.ts
}

model User {
  id        String     @id @default(uuid()) @db.Uuid
  email     String     @unique
  password  String
  resources Resource[]
  createdAt DateTime   @default(now()) @map("created_at")
  updatedAt DateTime   @updatedAt @map("updated_at")

  @@map("users")
}

model Resource {
  id          String    @id @default(uuid()) @db.Uuid
  title       String    @db.VarChar(200)
  description String?   @db.Text
  status      String    @default("active") @db.VarChar(20)
  userId      String    @map("user_id") @db.Uuid
  user        User      @relation(fields: [userId], references: [id], onDelete: Cascade)
  createdAt   DateTime  @default(now()) @map("created_at")
  updatedAt   DateTime  @updatedAt @map("updated_at")
  deletedAt   DateTime? @map("deleted_at")

  @@index([userId])
  @@map("resources")
}
```

```typescript
// prisma.config.ts
import 'dotenv/config';
import { defineConfig } from 'prisma/config';

export default defineConfig({
  schema: 'prisma/schema.prisma',
  datasource: { url: process.env.DATABASE_URL! },
});
```

---

## 4. NestJS Module with DI

```typescript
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

// src/prisma/prisma.module.ts
import { Global, Module } from '@nestjs/common';
import { PrismaService } from './prisma.service.js';

@Global()
@Module({
  providers: [PrismaService],
  exports: [PrismaService],
})
export class PrismaModule {}

// src/prisma/prisma.service.ts
import {
  Injectable,
  type OnModuleDestroy,
  type OnModuleInit,
} from '@nestjs/common';
import { PrismaPg } from '@prisma/adapter-pg';
import { PrismaClient } from '../generated/prisma/client.js';

@Injectable()
export class PrismaService
  extends PrismaClient
  implements OnModuleInit, OnModuleDestroy
{
  constructor() {
    super({
      adapter: new PrismaPg({ connectionString: process.env.DATABASE_URL! }),
    });
  }

  async onModuleInit() {
    await this.$connect();
  }

  async onModuleDestroy() {
    await this.$disconnect();
  }
}
```

---

## 5. Repository/Service Pattern

```typescript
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
```

---

## 6. Paginated Query with Prisma

`findPaginated` in `resources.repository.ts` (section 5).

---

## 7. Prisma Migration Example

```bash
# Generate and apply a new migration
npx prisma migrate dev --name add_resources_table

# Apply migrations in production
npx prisma migrate deploy

# Reset database (dev only)
npx prisma migrate reset
```

```sql
-- prisma/migrations/20240102000000_add_resources_table/migration.sql
CREATE TABLE "resources" (
    "id"          UUID         NOT NULL,
    "title"       VARCHAR(200) NOT NULL,
    "description" TEXT,
    "status"      VARCHAR(20)  NOT NULL DEFAULT 'active',
    "user_id"     UUID         NOT NULL,
    "created_at"  TIMESTAMP(3) NOT NULL DEFAULT CURRENT_TIMESTAMP,
    "updated_at"  TIMESTAMP(3) NOT NULL,
    "deleted_at"  TIMESTAMP(3),

    CONSTRAINT "resources_pkey" PRIMARY KEY ("id")
);

CREATE INDEX "resources_user_id_idx" ON "resources"("user_id");

ALTER TABLE "resources"
    ADD CONSTRAINT "resources_user_id_fkey"
    FOREIGN KEY ("user_id")
    REFERENCES "users"("id")
    ON DELETE CASCADE ON UPDATE CASCADE;
```

---

## 8. Vitest + Supertest Endpoint Test

```typescript
// src/modules/resources/resources.controller.spec.ts
// Runs without a database, because only the repository is a double. `vitest run` finds *.spec.ts;
// a test that needs a database goes into *.e2e-spec.ts with a config of its own:
// `vitest run --config ./vitest.config.e2e.ts` (see the NestJS SWC recipe).
// Before Vite 8 both configs must build the files with SWC (`unplugin-swc`).
import type { ExecutionContext, INestApplication } from '@nestjs/common';
import { Test } from '@nestjs/testing';
import request from 'supertest';
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest';
import { AppErrorFilter } from '../../common/filters/app-error.filter.js';
import { JwtAuthGuard } from '../../common/guards/jwt-auth.guard.js';
import { ResourcesController } from './resources.controller.js';
import { ResourcesRepository } from './resources.repository.js';
import { ResourcesService } from './resources.service.js';

const id = '5b2f7a2c-3f0e-4c55-9a53-0d6f1f1d7c11';
const page = { items: [{ id }], total: 1, page: 1, limit: 20, totalPages: 1 };
const repository = {
  create: vi.fn(async (_userId: string, data: object) => ({ id, ...data })),
  update: vi.fn(async (_id: string, data: object) => ({ id, ...data })),
  findOne: vi.fn(async (wanted: string) =>
    wanted === id ? { id, userId: 'user-1' } : null,
  ),
  findPaginated: vi.fn(async () => page),
};

async function startApp(signedIn: boolean): Promise<INestApplication> {
  const builder = Test.createTestingModule({
    imports: [], // the modules that JwtAuthGuard needs
    controllers: [ResourcesController],
    providers: [
      ResourcesService,
      { provide: ResourcesRepository, useValue: repository },
    ],
  });
  if (signedIn) {
    builder.overrideGuard(JwtAuthGuard).useValue({
      canActivate: (context: ExecutionContext) => {
        context.switchToHttp().getRequest().user = { id: 'user-1' };
        return true;
      },
    });
  }
  const app = (await builder.compile()).createNestApplication();
  app.useGlobalFilters(new AppErrorFilter());
  return app.init();
}

describe('ResourcesController', () => {
  let app: INestApplication;

  beforeAll(async () => {
    app = await startApp(true);
  });
  afterAll(() => app.close());

  it('POST /api/resources - creates a resource', async () => {
    const res = await request(app.getHttpServer())
      .post('/api/resources')
      .send({ title: 'Test Resource', description: 'Test description' });

    expect(res.status).toBe(201);
    expect(res.body).toEqual({
      id,
      title: 'Test Resource',
      description: 'Test description',
      status: 'active',
    });
  });

  it('PATCH /api/resources/:id - changes only the fields that were sent', async () => {
    const res = await request(app.getHttpServer())
      .patch(`/api/resources/${id}`)
      .send({ title: 'New title' });

    expect(res.status).toBe(200);
    expect(repository.update).toHaveBeenCalledWith(id, { title: 'New title' });
  });

  it('GET /api/resources - lists one page', async () => {
    const res = await request(app.getHttpServer()).get(
      '/api/resources?limit=20',
    );

    expect(res.status).toBe(200);
    expect(res.body).toEqual(page);
    expect(repository.findPaginated).toHaveBeenCalledWith('user-1', {
      page: 1,
      limit: 20,
    });
  });

  it('GET /api/resources/:id - returns 404 for an unknown id', async () => {
    const res = await request(app.getHttpServer()).get(
      '/api/resources/00000000-0000-4000-8000-000000000000',
    );

    expect(res.status).toBe(404);
  });

  it('GET /api/resources - returns 401 without a token', async () => {
    const guarded = await startApp(false);
    const res = await request(guarded.getHttpServer()).get('/api/resources');
    await guarded.close();

    expect(res.status).toBe(401);
  });
});
```
