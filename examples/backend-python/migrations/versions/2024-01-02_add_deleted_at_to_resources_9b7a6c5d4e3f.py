"""add deleted_at to resources

Revision ID: 9b7a6c5d4e3f
"""

import sqlalchemy as sa
from alembic import op

revision = "9b7a6c5d4e3f"
down_revision = "4f0c1d2e3a5b"


def upgrade() -> None:
    op.add_column(
        "resources",
        sa.Column("deleted_at", sa.DateTime(timezone=True), nullable=True),
    )


def downgrade() -> None:
    op.drop_column("resources", "deleted_at")
