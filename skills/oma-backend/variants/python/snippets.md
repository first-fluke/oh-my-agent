# Backend Agent - Code Snippets (Python / Litestar)

Copy-paste ready patterns. Use these as starting points, adapt to the specific task. Every file starts with a comment that names its path. The files of the endpoint are in `api-template.py`; the sections only name them.

---

## 1. Litestar Controller with Auth

In `api-template.py`:

- `# app/controllers/resource.py`: five routes, HTTP concerns only

---

## 2. msgspec Request/Response Structs

In `api-template.py`:

- `# app/schemas/resource.py`: `UNSET` separates "field omitted" from "field set to null"

Litestar validates a `JSONBody[...]` Struct before the handler runs and answers 400 on a constraint violation. Add a Litestar DTO only where the wire shape must differ from the Struct.

---

## 3. SQLAlchemy Model

In `api-template.py`:

- `# app/models/resource.py`: with soft delete

---

## 4. Dependency Injection

In `api-template.py`:

- `# app/core/database.py`: one request is one unit of work
- `# app/main.py`

```python
# app/services/user.py
import asyncio

from advanced_alchemy.extensions.litestar import providers
from advanced_alchemy.repository import SQLAlchemyAsyncRepository
from advanced_alchemy.service import SQLAlchemyAsyncRepositoryService

from app.core.errors import UnauthorizedError
from app.core.security import hash_password, verify_password
from app.models.user import User

# Checked for an unknown address, so that the answer takes as long as for a known one
NO_PASSWORD = hash_password("no user has this password")


class UserService(SQLAlchemyAsyncRepositoryService[User]):
    class Repo(SQLAlchemyAsyncRepository[User]):
        model_type = User

    repository_type = Repo

    async def authenticate(self, email: str, password: str) -> User:
        user = await self.get_one_or_none(email=email)
        # Argon2 needs a lot of time on purpose: not on the event loop
        valid, upgraded_hash = await asyncio.to_thread(
            verify_password, password, user.password if user else NO_PASSWORD
        )
        if user is None or not valid:
            raise UnauthorizedError("Wrong email or password")
        if upgraded_hash is not None:
            user = await self.update({"password": upgraded_hash}, item_id=user.id)
        return user


provide_users_service = providers.create_service_provider(UserService)
```

`create_service_dependencies` builds the service of a controller on the request-scoped session (section 1), `create_service_provider` that of a single handler or of another provider (section 5). `NamedDependency[...]` marks every injected parameter.

---

## 5. JWT Auth

```python
# app/core/auth.py
import os
from datetime import timedelta
from typing import Any
from uuid import UUID

from litestar import Response, post
from litestar.connection import ASGIConnection
from litestar.di import NamedDependency, Provide
from litestar.middleware.rate_limit import RateLimitConfig
from litestar.params import JSONBody
from litestar.security.jwt import JWTAuth, Token

from app.core.database import alchemy_config
from app.models.user import User
from app.schemas.auth import LoginRequest
from app.services.user import UserService, provide_users_service


async def retrieve_user_handler(
    token: Token, connection: ASGIConnection[Any, Any, Any, Any]
) -> User | None:
    try:
        user_id = UUID(token.sub)
    except ValueError:
        return None  # the middleware answers 401
    db_session = alchemy_config.provide_session(connection.app.state, connection.scope)
    async with UserService.new(session=db_session) as users_service:
        return await users_service.get_one_or_none(id=user_id)


jwt_auth = JWTAuth[User](
    retrieve_user_handler=retrieve_user_handler,
    token_secret=os.environ["JWT_SECRET"],  # fails at startup when unset
    default_token_expiration=timedelta(minutes=15),
    # Regular expressions: without the anchors, "/schema" would open "/api/schemas" as well
    exclude=["^/api/auth/login$", "^/schema(/|$)"],
)

# Five attempts a minute for one client address. Behind a proxy pass `identifier_for_request`, or all
# clients share one limit; with several instances use a shared store (Redis).
login_limit = RateLimitConfig(rate_limit=("minute", 5))


@post(
    "/api/auth/login",
    dependencies={"users_service": Provide(provide_users_service)},
    middleware=[login_limit.middleware],
)
async def login(
    data: JSONBody[LoginRequest],
    users_service: NamedDependency[UserService],
) -> Response[Any]:
    # Raises UnauthorizedError
    user = await users_service.authenticate(data.email, data.password)
    return jwt_auth.login(identifier=str(user.id), send_token_as_response_body=True)
```

---

## 6. Password Hashing

```python
# app/core/security.py
from pwdlib import PasswordHash
from pwdlib.hashers.argon2 import Argon2Hasher
from pwdlib.hashers.bcrypt import BcryptHasher

# The first hasher (Argon2id) is used for new hashes; bcrypt stays verifiable
# so legacy hashes can be upgraded on the next successful login.
# Requires pwdlib[argon2,bcrypt]. With no legacy hashes, use PasswordHash.recommended().
password_hash = PasswordHash((Argon2Hasher(), BcryptHasher()))


def hash_password(password: str) -> str:
    return password_hash.hash(password)


def verify_password(plain: str, hashed: str) -> tuple[bool, str | None]:
    """Return (valid, upgraded_hash). Persist upgraded_hash when it is not None."""
    return password_hash.verify_and_update(plain, hashed)
```

---

## 7. Repository and Service Pattern

In `api-template.py`:

- `# app/services/resource.py`: business rules and ownership checks; the repository in it is data access only

---

## 8. Paginated Query

In `api-template.py`: `list_for_user` of the service, and `filters` with `list_resources` of the controller.

---

## 9. Alembic Migration

```bash
# Generate a revision from the model metadata, review it, then apply it
litestar database make-migrations
litestar database upgrade
```

```python
# migrations/versions/2024-01-02_add_deleted_at_to_resources_9b7a6c5d4e3f.py
"""add deleted_at to resources

Revision ID: 9b7a6c5d4e3f
"""

import sqlalchemy as sa
from alembic import op

revision = "9b7a6c5d4e3f"
down_revision = "4f0c1d2e3a5b"


def upgrade() -> None:
    op.add_column(
        "resources",
        sa.Column("deleted_at", sa.DateTime(timezone=True), nullable=True),
    )


def downgrade() -> None:
    op.drop_column("resources", "deleted_at")
```

---

## 10. Test with `AsyncTestClient`

```python
# tests/conftest.py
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

# tests/test_resources.py
from litestar import Litestar
from litestar.status_codes import HTTP_201_CREATED, HTTP_401_UNAUTHORIZED
from litestar.testing import AsyncTestClient


async def test_create_resource(
    client: AsyncTestClient[Litestar], auth_headers: dict[str, str]
) -> None:
    response = await client.post(
        "/api/resources",
        json={"title": "Test", "description": "Test desc"},
        headers=auth_headers,  # {"Authorization": "Bearer <token>"}
    )
    assert response.status_code == HTTP_201_CREATED
    data = response.json()
    assert data["title"] == "Test"
    assert "id" in data


async def test_list_resources_requires_auth(client: AsyncTestClient[Litestar]) -> None:
    response = await client.get("/api/resources")
    assert response.status_code == HTTP_401_UNAUTHORIZED
```
