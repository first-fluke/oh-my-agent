import jwt from 'jsonwebtoken';

function secret(): string {
  const value = process.env.JWT_SECRET;
  if (!value) throw new Error('JWT_SECRET is not set');
  return value;
}

export function signAccessToken(userId: string): string {
  return jwt.sign({}, secret(), {
    algorithm: 'HS256',
    expiresIn: '15m',
    subject: userId,
  });
}

/** The id of the user, or null for a token that is not valid. */
export function readAccessToken(token: string): string | null {
  const key = secret();
  try {
    const { sub } = jwt.verify(token, key, { algorithms: ['HS256'] });
    return typeof sub === 'string' ? sub : null;
  } catch {
    return null;
  }
}
