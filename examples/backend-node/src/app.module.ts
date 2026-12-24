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
