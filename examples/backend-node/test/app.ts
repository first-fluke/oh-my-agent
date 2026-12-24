import 'dotenv/config';
import { randomUUID } from 'node:crypto';
import type { INestApplication } from '@nestjs/common';
import { Test } from '@nestjs/testing';
import * as argon2 from 'argon2';
import request from 'supertest';
import { AppModule } from '../src/app.module.js';
import { PrismaService } from '../src/prisma/prisma.service.js';

export async function startApp(): Promise<INestApplication> {
  const module = await Test.createTestingModule({
    imports: [AppModule],
  }).compile();
  return module.createNestApplication().init();
}

/** A new user each time, so that the tests need no empty database. */
export async function createUser(app: INestApplication) {
  const email = `${randomUUID()}@example.com`;
  const password = randomUUID();
  await app.get(PrismaService).user.create({
    data: { email, password: await argon2.hash(password) },
  });
  return { email, password };
}

/** The `Authorization` header of a new user. */
export async function signIn(app: INestApplication): Promise<string> {
  const res = await request(app.getHttpServer())
    .post('/api/auth/login')
    .send(await createUser(app))
    .expect(200);
  return `Bearer ${res.body.accessToken}`;
}
