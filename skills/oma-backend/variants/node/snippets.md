# Backend Agent - Code Snippets (Node.js / NestJS)

Copy-paste ready patterns. Use these as starting points, adapt to the specific task.

---

## 1. NestJS Controller with Auth Guard

```typescript
import {
  Controller,
  Get,
  Post,
  Patch,
  Delete,
  Body,
  Param,
  Query,
  ParseUUIDPipe,
  HttpCode,
  HttpStatus,
  UseGuards,
} from '@nestjs/common';
import { JwtAuthGuard } from '../../common/guards/jwt-auth.guard.js';
import { CurrentUser } from '../../common/decorators/current-user.decorator.js';
import { ZodValidationPipe } from '../../common/pipes/zod-validation.pipe.js';
import { ResourcesService } from './resources.service.js';
import {
  CreateResourceSchema,
  PaginationSchema,
  UpdateResourceSchema,
} from './dto/resource.dto.js';
import type { CreateResourceDto, PaginationDto, UpdateResourceDto } from './dto/resource.dto.js';
import type { User } from '../../generated/prisma/client.js';

@Controller('api/resources')
@UseGuards(JwtAuthGuard)
export class ResourcesController {
  constructor(private readonly resourcesService: ResourcesService) {}

  @Get()
  findAll(
    @Query(new ZodValidationPipe(PaginationSchema)) query: PaginationDto,
    @CurrentUser() user: User,
  ) {
    return this.resourcesService.findAll(user.id, query);
  }

  @Get(':id')
  findOne(
    @Param('id', ParseUUIDPipe) id: string,
    @CurrentUser() user: User,
  ) {
    return this.resourcesService.findOne(id, user.id);
  }

  @Post()
  @HttpCode(HttpStatus.CREATED)
  create(
    @Body(new ZodValidationPipe(CreateResourceSchema)) dto: CreateResourceDto,
    @CurrentUser() user: User,
  ) {
    return this.resourcesService.create(dto, user.id);
  }

  @Patch(':id')
  update(
    @Param('id', ParseUUIDPipe) id: string,
    @Body(new ZodValidationPipe(UpdateResourceSchema)) dto: UpdateResourceDto,
    @CurrentUser() user: User,
  ) {
    return this.resourcesService.update(id, dto, user.id);
  }

  @Delete(':id')
  @HttpCode(HttpStatus.NO_CONTENT)
  remove(
    @Param('id', ParseUUIDPipe) id: string,
    @CurrentUser() user: User,
  ) {
    return this.resourcesService.remove(id, user.id);
  }
}
```

Rate limit for the sign-in route (`@nestjs/throttler`). Behind a proxy set `trust proxy`, or all clients share one limit; with several instances give `ThrottlerModule` a shared store (Redis).

```typescript
// auth/auth.controller.ts
import { Body, Controller, HttpCode, HttpStatus, Post } from '@nestjs/common';
import { Throttle } from '@nestjs/throttler';
import { ZodValidationPipe } from '../common/pipes/zod-validation.pipe.js';
import { AuthService } from './auth.service.js';
import { LoginSchema } from './dto/login.dto.js';
import type { LoginDto } from './dto/login.dto.js';

@Controller('api/auth')
export class AuthController {
  constructor(private readonly authService: AuthService) {}

  @Post('login')
  @HttpCode(HttpStatus.OK)
  @Throttle({ default: { limit: 5, ttl: 60_000 } }) // five attempts a minute for one client
  login(@Body(new ZodValidationPipe(LoginSchema)) dto: LoginDto) {
    return this.authService.login(dto);
  }
}

// app.module.ts
import { Module } from '@nestjs/common';
import { APP_GUARD } from '@nestjs/core';
import { ThrottlerGuard, ThrottlerModule } from '@nestjs/throttler';

@Module({
  imports: [ThrottlerModule.forRoot({ throttlers: [{ limit: 100, ttl: 60_000 }] })],
  providers: [{ provide: APP_GUARD, useClass: ThrottlerGuard }], // `@Throttle` needs this guard
})
export class AppModule {}
```

---

## 2. Zod Schema Validation

```typescript
import { z } from 'zod';

// Schema definitions
const ResourceFields = z.object({
  title: z.string().min(1).max(200),
  description: z.string().max(1000).optional(),
  status: z.enum(['active', 'archived']),
});

// Defaults belong to creating only: `.partial()` keeps them, so an update would
// overwrite every field that the client left out.
export const CreateResourceSchema = ResourceFields.extend({
  status: ResourceFields.shape.status.default('active'),
});

export const UpdateResourceSchema = ResourceFields.partial();

export const PaginationSchema = z.object({
  page: z.coerce.number().int().min(1).default(1),
  limit: z.coerce.number().int().min(1).max(100).default(20),
  search: z.string().optional(),
});

// Inferred TypeScript types
export type CreateResourceDto = z.infer<typeof CreateResourceSchema>;
export type UpdateResourceDto = z.infer<typeof UpdateResourceSchema>;
export type PaginationDto = z.infer<typeof PaginationSchema>;

// NestJS pipe for Zod validation
import { PipeTransform, Injectable, BadRequestException } from '@nestjs/common';
import { z, ZodType } from 'zod';

@Injectable()
export class ZodValidationPipe implements PipeTransform {
  constructor(private readonly schema: ZodType) {}

  transform(value: unknown) {
    const result = this.schema.safeParse(value);
    if (!result.success) {
      throw new BadRequestException(z.flattenError(result.error));
    }
    return result.data;
  }
}
```

---

## 3. Prisma Model Example

```prisma
// schema.prisma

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
import { Module } from '@nestjs/common';
import { ResourcesController } from './resources.controller.js';
import { ResourcesService } from './resources.service.js';
import { ResourcesRepository } from './resources.repository.js';
import { PrismaModule } from '../../prisma/prisma.module.js';

@Module({
  imports: [PrismaModule],
  controllers: [ResourcesController],
  providers: [ResourcesService, ResourcesRepository],
  exports: [ResourcesService],
})
export class ResourcesModule {}

// prisma/prisma.module.ts
import { Global, Module } from '@nestjs/common';
import { PrismaService } from './prisma.service.js';

@Global()
@Module({
  providers: [PrismaService],
  exports: [PrismaService],
})
export class PrismaModule {}

// prisma/prisma.service.ts
import { Injectable, OnModuleInit, OnModuleDestroy } from '@nestjs/common';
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
// resources.repository.ts (`findPaginated` is in section 6)
import { Injectable } from '@nestjs/common';
import { PrismaService } from '../../prisma/prisma.service.js';
import type { Prisma, Resource } from '../../generated/prisma/client.js';

@Injectable()
export class ResourcesRepository {
  constructor(private readonly prisma: PrismaService) {}

  async findOne(id: string, userId: string): Promise<Resource | null> {
    return this.prisma.resource.findFirst({
      where: { id, userId, deletedAt: null },
    });
  }

  async create(data: Prisma.ResourceCreateInput): Promise<Resource> {
    return this.prisma.resource.create({ data });
  }

  async update(id: string, data: Prisma.ResourceUpdateInput): Promise<Resource> {
    return this.prisma.resource.update({ where: { id }, data });
  }

  async softDelete(id: string): Promise<Resource> {
    return this.prisma.resource.update({
      where: { id },
      data: { deletedAt: new Date() },
    });
  }
}

// resources.service.ts
import { Injectable } from '@nestjs/common';
import { AppError } from '../../common/errors/app-error.js';
import { ResourcesRepository } from './resources.repository.js';
import type { PaginatedResult } from './resources.repository.js';
import type { CreateResourceDto, PaginationDto, UpdateResourceDto } from './dto/resource.dto.js';
import type { Resource } from '../../generated/prisma/client.js';

@Injectable()
export class ResourcesService {
  constructor(private readonly resourcesRepo: ResourcesRepository) {}

  async findAll(userId: string, query: PaginationDto): Promise<PaginatedResult<Resource>> {
    return this.resourcesRepo.findPaginated(userId, query.page, query.limit, query.search);
  }

  async findOne(id: string, userId: string): Promise<Resource> {
    const resource = await this.resourcesRepo.findOne(id, userId);
    // Domain errors only; AppErrorFilter maps them to HTTP (see api-template.ts)
    if (!resource) throw new AppError('not_found', `Resource ${id} not found`);
    if (resource.userId !== userId) throw new AppError('forbidden', 'Access denied');
    return resource;
  }

  async create(dto: CreateResourceDto, userId: string): Promise<Resource> {
    return this.resourcesRepo.create({ ...dto, user: { connect: { id: userId } } });
  }

  async update(id: string, dto: UpdateResourceDto, userId: string): Promise<Resource> {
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

```typescript
import { Injectable } from '@nestjs/common';
import { PrismaService } from '../../prisma/prisma.service.js';
import type { Resource } from '../../generated/prisma/client.js';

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
    page: number = 1,
    limit: number = 20,
    search?: string,
  ): Promise<PaginatedResult<Resource>> {
    const where = {
      userId,
      deletedAt: null,
      ...(search && {
        title: { contains: search, mode: 'insensitive' as const },
      }),
    };

    const [items, total] = await this.prisma.$transaction([
      this.prisma.resource.findMany({
        where,
        skip: (page - 1) * limit,
        take: limit,
        orderBy: { createdAt: 'desc' },
      }),
      this.prisma.resource.count({ where }),
    ]);

    return {
      items,
      total,
      page,
      limit,
      totalPages: Math.ceil(total / limit),
    };
  }
}
```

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
-- Migration file: prisma/migrations/20240101000000_add_resources_table/migration.sql

CREATE TABLE "resources" (
    "id"          UUID         NOT NULL DEFAULT gen_random_uuid(),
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
// resources.controller.spec.ts
// Runs without a database, because only the repository is a double. `vitest run` finds *.spec.ts;
// a test that needs a database goes into *.e2e-spec.ts with a config of its own:
// `vitest run --config ./vitest.config.e2e.ts` (see the NestJS SWC recipe).
// Before Vite 8 both configs must build the files with SWC (`unplugin-swc`).
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest';
import type { ExecutionContext, INestApplication } from '@nestjs/common';
import { Test } from '@nestjs/testing';
import request from 'supertest';
import { AppErrorFilter } from '../../common/filters/app-error.filter.js';
import { JwtAuthGuard } from '../../common/guards/jwt-auth.guard.js';
import { ResourcesController } from './resources.controller.js';
import { ResourcesRepository } from './resources.repository.js';
import { ResourcesService } from './resources.service.js';

const id = '5b2f7a2c-3f0e-4c55-9a53-0d6f1f1d7c11';
const repository = {
  create: vi.fn(async (data: object) => ({ id, ...data })),
  update: vi.fn(async (_id: string, data: object) => ({ id, ...data })),
  findOne: vi.fn(async (wanted: string) => (wanted === id ? { id, userId: 'user-1' } : null)),
  findPaginated: vi.fn(async () => ({ items: [{ id }], total: 1, page: 1, limit: 20, totalPages: 1 })),
};

async function startApp({ signedIn }: { signedIn: boolean }): Promise<INestApplication> {
  const builder = Test.createTestingModule({
    imports: [], // the modules that JwtAuthGuard needs
    controllers: [ResourcesController],
    providers: [ResourcesService, { provide: ResourcesRepository, useValue: repository }],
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
    app = await startApp({ signedIn: true });
  });
  afterAll(() => app.close());

  it('POST /api/resources - creates a resource', async () => {
    const res = await request(app.getHttpServer())
      .post('/api/resources')
      .send({ title: 'Test Resource', description: 'Test description' });

    expect(res.status).toBe(201);
    expect(res.body).toMatchObject({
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
    const res = await request(app.getHttpServer()).get('/api/resources?limit=20');

    expect(res.status).toBe(200);
    expect(res.body).toMatchObject({ items: [{ id }], total: 1 });
    expect(repository.findPaginated).toHaveBeenCalledWith('user-1', 1, 20, undefined);
  });

  it('GET /api/resources/:id - returns 404 for an unknown id', async () => {
    const res = await request(app.getHttpServer())
      .get('/api/resources/00000000-0000-4000-8000-000000000000');

    expect(res.status).toBe(404);
  });

  it('GET /api/resources - returns 401 without a token', async () => {
    const guarded = await startApp({ signedIn: false });
    const res = await request(guarded.getHttpServer()).get('/api/resources');
    await guarded.close();

    expect(res.status).toBe(401);
  });
});
```
