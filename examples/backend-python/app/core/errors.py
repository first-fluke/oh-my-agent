from typing import Any

from litestar import Request, Response
from litestar.status_codes import (
    HTTP_400_BAD_REQUEST,
    HTTP_401_UNAUTHORIZED,
    HTTP_403_FORBIDDEN,
    HTTP_404_NOT_FOUND,
    HTTP_500_INTERNAL_SERVER_ERROR,
)


# Services raise these; controllers never build HTTP errors by hand.
class AppError(Exception):
    status_code = HTTP_500_INTERNAL_SERVER_ERROR
    code = "internal_error"

    def __init__(self, message: str) -> None:
        super().__init__(message)
        self.message = message


class BadRequestError(AppError):
    status_code = HTTP_400_BAD_REQUEST
    code = "bad_request"


class UnauthorizedError(AppError):
    status_code = HTTP_401_UNAUTHORIZED
    code = "unauthorized"


class ForbiddenError(AppError):
    status_code = HTTP_403_FORBIDDEN
    code = "forbidden"


class NotFoundError(AppError):
    status_code = HTTP_404_NOT_FOUND
    code = "not_found"


def app_error_handler(
    _request: Request[Any, Any, Any], exc: AppError
) -> Response[dict[str, str]]:
    return Response(
        {"code": exc.code, "message": exc.message},
        status_code=exc.status_code,
    )
