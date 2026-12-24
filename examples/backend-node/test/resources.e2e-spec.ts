import type { INestApplication } from '@nestjs/common';
import request from 'supertest';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { PrismaService } from '../src/prisma/prisma.service.js';
import { signIn, startApp } from './app.js';

describe('Resources', () => {
  let app: INestApplication;
  let owner: string;

  const send = (
    method: 'get' | 'post' | 'patch' | 'delete',
    path = '',
    authorization = owner,
  ) =>
    request(app.getHttpServer())
      [method](`/api/resources${path}`)
      .set('Authorization', authorization);

  beforeAll(async () => {
    app = await startApp();
    owner = await signIn(app);
  });
  afterAll(() => app.close());

  it('keeps a resource archived when only its title changes', async () => {
    const { body } = await send('post')
      .send({ title: 'Old', status: 'archived' })
      .expect(201);
    await send('patch', `/${body.id}`).send({ title: 'New' }).expect(200);

    const res = await send('get', `/${body.id}`).expect(200);

    expect(res.body).toMatchObject({ title: 'New', status: 'archived' });
  });

  it('lists page by page, each resource once', async () => {
    const lister = await signIn(app);
    const titles = Array.from({ length: 9 }, (_, i) => `Report ${i}`);
    const created = await Promise.all(
      [...titles, 'Something else'].map((title) =>
        send('post', '', lister).send({ title }).expect(201),
      ),
    );
    // Rows with the same time have no order of their own.
    await app.get(PrismaService).resource.updateMany({
      where: { id: { in: created.map((res) => res.body.id) } },
      data: { createdAt: new Date() },
    });

    const pages = await Promise.all(
      [1, 2, 3, 4, 5].map((page) =>
        send('get', `?search=report&limit=2&page=${page}`, lister).expect(200),
      ),
    );

    expect(pages[0]?.body).toMatchObject({ total: 9, totalPages: 5, limit: 2 });
    const found = pages.flatMap((res) =>
      res.body.items.map((item: { title: string }) => item.title),
    );
    expect(found.sort()).toEqual(titles);
    await send('get', '?status=archived', lister).expect(200, {
      items: [],
      total: 0,
      page: 1,
      limit: 20,
      totalPages: 0,
    });
  });

  it('shows a resource to its owner only, until it is deleted', async () => {
    const { body } = await send('post').send({ title: 'Mine' }).expect(201);
    const other = await signIn(app);
    await send('get', `/${body.id}`, other).expect(404);
    await send('delete', `/${body.id}`, other).expect(404);

    await send('delete', `/${body.id}`).expect(204);

    await send('get', `/${body.id}`).expect(404);
    const row = await app
      .get(PrismaService)
      .resource.findUnique({ where: { id: body.id } });
    expect(row?.deletedAt).toBeInstanceOf(Date);
  });

  it('names the fields of invalid input', async () => {
    const res = await send('post').send({ title: '' }).expect(400);

    expect(res.body.errors.fieldErrors).toEqual({
      title: ['Title is required'],
    });
    await send('get', '/not-a-uuid').expect(400);
  });
});
