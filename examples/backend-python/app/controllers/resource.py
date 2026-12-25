from typing import Annotated, Any
from uuid import UUID

from advanced_alchemy.extensions.litestar import providers
from advanced_alchemy.filters import FilterTypes, LimitOffset
from advanced_alchemy.service import OffsetPagination
from litestar import Controller, Request, delete, get, patch, post
from litestar.di import NamedDependency, Provide
from litestar.params import FromPath, JSONBody, QueryParameter, SkipValidation
from litestar.security.jwt import Token

from app.models.user import User
from app.schemas.resource import ResourceCreate, ResourceResponse, ResourceUpdate
from app.services.resource import ResourceService


def provide_page(
    current_page: Annotated[int, QueryParameter(name="currentPage", ge=1)] = 1,
    page_size: Annotated[int, QueryParameter(name="pageSize", ge=1, le=100)] = 20,
) -> LimitOffset:
    return LimitOffset(limit=page_size, offset=page_size * (current_page - 1))


# HTTP concerns only: the service owns business rules and ownership checks
class ResourceController(Controller):
    path = "/api/resources"
    # Provides `resource_service`, and `filters` with the page and the search of the query string
    dependencies = providers.create_service_dependencies(
        ResourceService,
        "resource_service",
        filters={
            "pagination_type": "limit_offset",
            "search": "title",
            "search_ignore_case": True,
        },
    ) | {
        # The provider of the library accepts a page of any size
        "limit_offset_filter": Provide(provide_page, sync_to_thread=False),
    }

    # JWTAuth protects every route that is not excluded and sets request.user
    @get()
    async def list_resources(
        self,
        request: Request[User, Token, Any],
        resource_service: NamedDependency[ResourceService],
        filters: NamedDependency[SkipValidation[list[FilterTypes]]],
    ) -> OffsetPagination[ResourceResponse]:
        results, total = await resource_service.list_for_user(request.user.id, *filters)
        return resource_service.to_schema(
            results, total, filters=filters, schema_type=ResourceResponse
        )

    @get("/{resource_id:uuid}")
    async def get_resource(
        self,
        request: Request[User, Token, Any],
        resource_service: NamedDependency[ResourceService],
        resource_id: FromPath[UUID],
    ) -> ResourceResponse:
        resource = await resource_service.get_for_user(resource_id, request.user.id)
        return resource_service.to_schema(resource, schema_type=ResourceResponse)

    @post()
    async def create_resource(
        self,
        request: Request[User, Token, Any],
        resource_service: NamedDependency[ResourceService],
        data: JSONBody[ResourceCreate],
    ) -> ResourceResponse:
        """Answers 201 by default"""
        resource = await resource_service.create_for_user(request.user.id, data)
        return resource_service.to_schema(resource, schema_type=ResourceResponse)

    @patch("/{resource_id:uuid}")
    async def update_resource(
        self,
        request: Request[User, Token, Any],
        resource_service: NamedDependency[ResourceService],
        resource_id: FromPath[UUID],
        data: JSONBody[ResourceUpdate],
    ) -> ResourceResponse:
        """Partial update: only provided fields change."""
        resource = await resource_service.update_for_user(
            resource_id, request.user.id, data
        )
        return resource_service.to_schema(resource, schema_type=ResourceResponse)

    @delete("/{resource_id:uuid}")
    async def delete_resource(
        self,
        request: Request[User, Token, Any],
        resource_service: NamedDependency[ResourceService],
        resource_id: FromPath[UUID],
    ) -> None:
        """Soft delete, answers 204 by default"""
        await resource_service.delete_for_user(resource_id, request.user.id)
