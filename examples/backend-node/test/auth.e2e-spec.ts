import type { INestApplication } from '@nestjs/common';
import request from 'supertest';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { createUser, startApp } from './app.js';

describe('Sign-in', () => {
  let app: INestApplication;

  beforeAll(async () => {
    app = await startApp();
  });
  afterAll(() => app.close());

  it('takes the right password only, and five attempts a minute', async () => {
    const { email, password } = await createUser(app);
    const attempt = async (body: object) => {
      const res = await request(app.getHttpServer())
        .post('/api/auth/login')
        .send(body);
      return res.status;
    };

    expect(await attempt({ email, password })).toBe(200);
    expect(await attempt({ email, password: 'wrong' })).toBe(401);
    expect(await attempt({ email: 'nobody@example.com', password })).toBe(401);
    expect(await attempt({ email })).toBe(400);
    expect(await attempt({ email, password })).toBe(200);
    expect(await attempt({ email, password })).toBe(429);
  });

  it('refuses a token that it did not sign', async () => {
    const res = await request(app.getHttpServer())
      .get('/api/resources')
      .set('Authorization', 'Bearer eyJhbGciOiJub25lIn0.eyJzdWIiOiIxIn0.');

    expect(res.status).toBe(401);
  });
});
