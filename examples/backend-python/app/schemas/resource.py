from datetime import datetime
from typing import Annotated
from uuid import UUID

import msgspec

Title = Annotated[str, msgspec.Meta(min_length=1, max_length=200)]
Description = Annotated[str, msgspec.Meta(max_length=1000)]


class ResourceCreate(msgspec.Struct):
    title: Title
    description: Description | None = None


class ResourceUpdate(msgspec.Struct, omit_defaults=True):
    # UNSET separates "field omitted" from "field set to null"
    title: Title | msgspec.UnsetType = msgspec.UNSET
    description: Description | None | msgspec.UnsetType = msgspec.UNSET


class ResourceResponse(msgspec.Struct):
    id: UUID
    title: str
    description: str | None
    user_id: UUID
    created_at: datetime
    updated_at: datetime
