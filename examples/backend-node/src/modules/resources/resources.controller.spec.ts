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
