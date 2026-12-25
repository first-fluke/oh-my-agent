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
