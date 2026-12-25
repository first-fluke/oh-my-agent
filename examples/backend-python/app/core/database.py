import os

from advanced_alchemy.extensions.litestar import (
    AlembicAsyncConfig,
    AsyncSessionConfig,
    SQLAlchemyAsyncConfig,
    SQLAlchemyPlugin,
)

alchemy_config = SQLAlchemyAsyncConfig(
    connection_string=os.environ["DATABASE_URL"],  # fails at startup when unset
    session_config=AsyncSessionConfig(expire_on_commit=False),
    # One request is one unit of work: commit on a 2xx response, roll back otherwise
    before_send_handler="autocommit",
    # Without this, `make-migrations` overlooks a changed column type or length
    alembic_config=AlembicAsyncConfig(compare_type=True),
)
alchemy_plugin = SQLAlchemyPlugin(config=alchemy_config)  # provides `db_session`
