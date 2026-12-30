import logging

from fastapi import Request
from fastapi.responses import JSONResponse

from core import error_payload

logger = logging.getLogger("helo.api")


async def unhandled_exception_handler(request: Request, exc: Exception) -> JSONResponse:
    request.state.error_code = "internal_server_error"
    logger.exception(
        "Unhandled API error request_id=%s method=%s path=%s error_type=%s",
        getattr(request.state, "request_id", "-"),
        request.method,
        request.url.path,
        type(exc).__name__,
    )
    request_id = getattr(request.state, "request_id", None)
    headers = {"X-Request-ID": request_id} if request_id else None
    return JSONResponse(
        status_code=500,
        content=error_payload("internal_server_error", "Internal server error"),
        headers=headers,
    )
