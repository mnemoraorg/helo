from http import HTTPStatus

from fastapi import Request
from fastapi.encoders import jsonable_encoder
from fastapi.responses import JSONResponse
from starlette.exceptions import HTTPException

from core import error_payload


def _error_code(status_code: int) -> str:
    try:
        return HTTPStatus(status_code).phrase.lower().replace(" ", "_").replace("-", "_")
    except ValueError:
        return "http_error"


async def http_exception_handler(request: Request, exc: HTTPException) -> JSONResponse:
    error_code = _error_code(exc.status_code)
    request.state.error_code = error_code
    message = exc.detail if isinstance(exc.detail, str) else "Request failed"
    details = None if exc.detail is None or isinstance(exc.detail, str) else exc.detail
    return JSONResponse(
        status_code=exc.status_code,
        content=error_payload(error_code, message, jsonable_encoder(details)),
        headers=exc.headers,
    )
