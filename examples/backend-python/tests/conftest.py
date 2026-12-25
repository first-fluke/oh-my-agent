import os
from collections.abc import AsyncIterator, Awaitable, Callable
from uuid import uuid4

import pytest
from litestar import Litestar
from litestar.testing import AsyncTestClient
from sqlalchemy.ext.asyncio import AsyncSession, create_async_engine
from sqlalchemy.pool import NullPool

from app.core.auth import jwt_auth
from app.core.security import hash_password
from app.main import app
from app.models.user import User
from app.services.user import UserService

PASSWORD = "correct horse battery staple"


# Async tests and fixtures need a plugin: anyio, or pytest-asyncio with `asyncio_mode = "auto"`
@pytest.fixture
async def client() -> AsyncIterator[AsyncTestClient[Litestar]]:
    async with AsyncTestClient(app=app) as test_client:
        yield test_client


@pytest.fixture
async def session() -> AsyncIterator[AsyncSession]:
    # The test client runs the app in an event loop of its own, and a connection works
    # in one loop only: never use the engine of the app in a test
    engine = create_async_engine(os.environ["DATABASE_URL"], poolclass=NullPool)
    async with AsyncSession(engine, expire_on_commit=False) as db_session:
        yield db_session
    await engine.dispose()


@pytest.fixture
def create_user(session: AsyncSession) -> Callable[[], Awaitable[User]]:
    """Makes a new user each time, so that the tests need no empty database."""

    async def create() -> User:
        async with UserService.new(session=session) as users:
            return await users.create(
                {
                    "email": f"{uuid4()}@example.com",
                    "password": hash_password(PASSWORD),
                },
                auto_commit=True,
            )

    return create


def headers_of(user: User) -> dict[str, str]:
    return {"Authorization": f"Bearer {jwt_auth.create_token(identifier=str(user.id))}"}


@pytest.fixture
async def auth_headers(create_user: Callable[[], Awaitable[User]]) -> dict[str, str]:
    return headers_of(await create_user())
