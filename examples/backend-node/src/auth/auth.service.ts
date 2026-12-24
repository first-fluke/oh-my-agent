import { randomBytes } from 'node:crypto';
import { Injectable } from '@nestjs/common';
import * as argon2 from 'argon2';
import { AppError } from '../common/errors/app-error.js';
import { signAccessToken } from './access-token.js';
import type { LoginDto } from './dto/login.dto.js';
import { UsersRepository } from './users.repository.js';

// Checked for an unknown address, so that the answer takes as long as for a
// known one.
const NO_PASSWORD = await argon2.hash(randomBytes(32));

@Injectable()
export class AuthService {
  constructor(private readonly usersRepo: UsersRepository) {}

  async login({ email, password }: LoginDto): Promise<{ accessToken: string }> {
    const user = await this.usersRepo.findByEmail(email);
    const matches = await argon2.verify(
      user?.password ?? NO_PASSWORD,
      password,
    );
    if (!user || !matches) {
      throw new AppError('unauthorized', 'Wrong email or password');
    }
    return { accessToken: signAccessToken(user.id) };
  }
}
