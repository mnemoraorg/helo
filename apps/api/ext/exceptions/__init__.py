from fastapi import FastAPI
from fastapi.exceptions import RequestValidationError
from starlette.exceptions import HTTPException

from .http import http_exception_handler
from .unhandled import unhandled_exception_handler
from .validation import request_validation_error_handler

__all__ = [
    "http_exception_handler",
    "register_exception_handlers",
    "request_validation_error_handler",
    "unhandled_exception_handler",
]


def register_exception_handlers(app: FastAPI) -> None:
    app.add_exception_handler(HTTPException, http_exception_handler)
    app.add_exception_handler(RequestValidationError, request_validation_error_handler)
    app.add_exception_handler(Exception, unhandled_exception_handler)
