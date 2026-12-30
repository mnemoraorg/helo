from fastapi import FastAPI

from .request_context import RequestContextMiddleware
from .request_logging import RequestLoggingMiddleware

__all__ = ["RequestContextMiddleware", "RequestLoggingMiddleware", "register_middleware"]


def register_middleware(app: FastAPI) -> None:
    app.add_middleware(RequestLoggingMiddleware)
    app.add_middleware(RequestContextMiddleware)
