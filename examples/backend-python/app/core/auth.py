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
