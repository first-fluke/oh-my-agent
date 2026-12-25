from collections.abc import Sequence
from datetime import UTC, datetime
from uuid import UUID

from advanced_alchemy.filters import FilterTypes
from advanced_alchemy.repository import SQLAlchemyAsyncRepository
from advanced_alchemy.service import SQLAlchemyAsyncRepositoryService, schema_dump

from app.core.errors import ForbiddenError, NotFoundError
from app.models.resource import Resource
from app.schemas.resource import ResourceCreate, ResourceUpdate


class ResourceService(SQLAlchemyAsyncRepositoryService[Resource]):
    """Business rules and ownership checks. Writes are flushed; the request-scoped session commits them."""

    class Repo(SQLAlchemyAsyncRepository[Resource]):
        """Data access only."""

        model_type = Resource

    repository_type = Repo

    async def list_for_user(
        self, user_id: UUID, *filters: FilterTypes
    ) -> tuple[Sequence[Resource], int]:
        return await self.get_many_and_count(
            *filters,
            Resource.user_id == user_id,
            Resource.deleted_at.is_(None),
            order_by=(Resource.id, True),  # newest first: a UUIDv7 starts with the time
        )

    async def get_for_user(self, resource_id: UUID, user_id: UUID) -> Resource:
        resource = await self.get_one_or_none(
            Resource.deleted_at.is_(None), id=resource_id
        )
        if resource is None:
            raise NotFoundError(f"Resource {resource_id} not found")
        if resource.user_id != user_id:
            raise ForbiddenError("Access denied")
        return resource

    async def create_for_user(self, user_id: UUID, data: ResourceCreate) -> Resource:
        return await self.create({**schema_dump(data), "user_id": user_id})

    async def update_for_user(
        self, resource_id: UUID, user_id: UUID, data: ResourceUpdate
    ) -> Resource:
        await self.get_for_user(resource_id, user_id)
        # schema_dump drops UNSET fields, so only provided fields change
        return await self.update(schema_dump(data), item_id=resource_id)

    async def delete_for_user(self, resource_id: UUID, user_id: UUID) -> None:
        await self.get_for_user(resource_id, user_id)
        # Soft delete: stamp deleted_at instead of removing the row
        await self.update({"deleted_at": datetime.now(UTC)}, item_id=resource_id)
