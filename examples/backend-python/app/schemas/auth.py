import msgspec


class LoginRequest(msgspec.Struct):
    email: str
    password: str
