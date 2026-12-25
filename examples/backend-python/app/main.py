from litestar import Litestar

from app.controllers.resource import ResourceController
from app.core.auth import jwt_auth, login
from app.core.database import alchemy_plugin
from app.core.errors import AppError, app_error_handler

app = Litestar(
    route_handlers=[ResourceController, login],
    plugins=[alchemy_plugin],
    on_app_init=[jwt_auth.on_app_init],
    exception_handlers={AppError: app_error_handler},
)
