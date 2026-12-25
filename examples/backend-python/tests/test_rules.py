from collections.abc import Awaitable, Callable
from uuid import UUID

from litestar import Litestar
from litestar.testing import AsyncTestClient
from sqlalchemy.ext.asyncio import AsyncSession

from app.models.resource import Resource
from app.models.user import User
from tests.conftest import headers_of

Client = AsyncTestClient[Litestar]
CreateUser = Callable[[], Awaitable[User]]


async def test_update_changes_only_the_fields_that_were_sent(
    client: Client, auth_headers: dict[str, str]
) -> None:
    created = await client.post(
        "/api/resources",
        json={"title": "Old", "description": "Stays"},
        headers=auth_headers,
    )
    url = f"/api/resources/{created.json()['id']}"

    renamed = await client.patch(url, json={"title": "New"}, headers=auth_headers)
    cleared = await client.patch(url, json={"description": None}, headers=auth_headers)

    assert (renamed.json()["title"], renamed.json()["description"]) == ("New", "Stays")
    assert (cleared.json()["title"], cleared.json()["description"]) == ("New", None)


async def test_list_has_each_resource_once(
    client: Client, auth_headers: dict[str, str]
) -> None:
    titles = [f"Report {number}" for number in range(5)]
    for title in [*titles, "Something else"]:
        await client.post("/api/resources", json={"title": title}, headers=auth_headers)

    pages = [
        (
            await client.get(
                "/api/resources",
                params={
                    "searchString": "report",
                    "pageSize": 2,
                    "currentPage": number,
                },
                headers=auth_headers,
            )
        ).json()
        for number in (1, 2, 3)
    ]

    assert [page["total"] for page in pages] == [5, 5, 5]
    newest_first = [item["title"] for page in pages for item in page["items"]]
    assert newest_first == titles[::-1]


async def test_one_page_has_at_most_100_resources(
    client: Client, auth_headers: dict[str, str]
) -> None:
    response = await client.get("/api/resources?pageSize=101", headers=auth_headers)

    assert response.status_code == 400


async def test_only_the_owner_sees_a_resource_until_it_is_deleted(
    client: Client,
    session: AsyncSession,
    create_user: CreateUser,
    auth_headers: dict[str, str],
) -> None:
    created = await client.post(
        "/api/resources", json={"title": "Mine"}, headers=auth_headers
    )
    url = f"/api/resources/{created.json()['id']}"
    other = headers_of(await create_user())
    assert (await client.get(url, headers=other)).status_code == 403
    assert (await client.delete(url, headers=other)).status_code == 403

    assert (await client.delete(url, headers=auth_headers)).status_code == 204

    assert (await client.get(url, headers=auth_headers)).status_code == 404
    row = await session.get(Resource, UUID(created.json()["id"]))
    assert row is not None and row.deleted_at is not None


async def test_invalid_input_answers_400(
    client: Client, auth_headers: dict[str, str]
) -> None:
    response = await client.post(
        "/api/resources", json={"title": ""}, headers=auth_headers
    )

    assert response.status_code == 400
