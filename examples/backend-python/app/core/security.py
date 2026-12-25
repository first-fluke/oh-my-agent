from pwdlib import PasswordHash
from pwdlib.hashers.argon2 import Argon2Hasher
from pwdlib.hashers.bcrypt import BcryptHasher

# The first hasher (Argon2id) is used for new hashes; bcrypt stays verifiable
# so legacy hashes can be upgraded on the next successful login.
# Requires pwdlib[argon2,bcrypt]. With no legacy hashes, use PasswordHash.recommended().
password_hash = PasswordHash((Argon2Hasher(), BcryptHasher()))


def hash_password(password: str) -> str:
    return password_hash.hash(password)


def verify_password(plain: str, hashed: str) -> tuple[bool, str | None]:
    """Return (valid, upgraded_hash). Persist upgraded_hash when it is not None."""
    return password_hash.verify_and_update(plain, hashed)
