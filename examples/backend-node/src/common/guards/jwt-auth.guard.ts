import {
  Injectable,
  UnauthorizedException,
  type CanActivate,
  type ExecutionContext,
} from '@nestjs/common';
import type { Request } from 'express';
import { readAccessToken } from '../../auth/access-token.js';
import type { SignedInUser } from '../decorators/current-user.decorator.js';

@Injectable()
export class JwtAuthGuard implements CanActivate {
  canActivate(context: ExecutionContext): boolean {
    const request = context
      .switchToHttp()
      .getRequest<Request & { user?: SignedInUser }>();
    const [scheme, token] = request.headers.authorization?.split(' ') ?? [];
    const id = scheme === 'Bearer' && token ? readAccessToken(token) : null;
    if (!id) throw new UnauthorizedException();
    request.user = { id };
    return true;
  }
}
