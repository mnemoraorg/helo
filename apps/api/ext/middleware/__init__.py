from fastapi import FastAPI

from .request_context import RequestContextMiddleware

__all__ = ["RequestContextMiddleware", "register_middleware"]


def register_middleware(app: FastAPI) -> None:
    app.add_middleware(RequestContextMiddleware)
