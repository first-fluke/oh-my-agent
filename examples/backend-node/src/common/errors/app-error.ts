export type AppErrorCode =
  'unauthorized' | 'forbidden' | 'not_found' | 'conflict';

/** Services throw this, never HTTP exceptions. */
export class AppError extends Error {
  constructor(
    readonly code: AppErrorCode,
    message: string,
  ) {
    super(message);
  }
}
