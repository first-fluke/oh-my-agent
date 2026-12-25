from collections.abc import Awaitable, Callable

from litestar import Litestar
from litestar.testing import AsyncTestClient

from app.models.user import User
from tests.conftest import PASSWORD


async def test_login_takes_the_right_password_and_five_attempts_a_minute(
    client: AsyncTestClient[Litestar], create_user: Callable[[], Awaitable[User]]
) -> None:
    user = await create_user()

    async def attempt(email: str, password: str) -> tuple[int, str]:
        response = await client.post(
            "/api/auth/login", json={"email": email, "password": password}
        )
        return response.status_code, response.json().get("token", "")

    status, token = await attempt(user.email, PASSWORD)
    assert status == 201
    listed = await client.get(
        "/api/resources", headers={"Authorization": f"Bearer {token}"}
    )
    assert listed.status_code == 200
    assert (await attempt(user.email, "wrong"))[0] == 401
    assert (await attempt("nobody@example.com", PASSWORD))[0] == 401
    assert (await attempt(user.email, "wrong"))[0] == 401
    assert (await attempt(user.email, PASSWORD))[0] == 201
    assert (await attempt(user.email, PASSWORD))[0] == 429
