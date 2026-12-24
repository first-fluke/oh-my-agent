import { createParamDecorator, type ExecutionContext } from '@nestjs/common';

/** What JwtAuthGuard reads from the token. */
export interface SignedInUser {
  id: string;
}

export const CurrentUser = createParamDecorator(
  (_data: unknown, context: ExecutionContext): SignedInUser =>
    context.switchToHttp().getRequest<{ user: SignedInUser }>().user,
);
