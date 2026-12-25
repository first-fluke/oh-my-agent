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
