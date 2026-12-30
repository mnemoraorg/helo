from typing import Any

from fastapi import Request
from fastapi.encoders import jsonable_encoder
from fastapi.exceptions import RequestValidationError
from fastapi.responses import JSONResponse

from core import error_payload


def _validation_error_details(exc: RequestValidationError) -> Any:
    errors: list[dict[str, Any]] = []
    for error in exc.errors():
        safe_error = {key: value for key, value in error.items() if key != "input"}
        errors.append(safe_error)
    return jsonable_encoder(errors)


async def request_validation_error_handler(
    request: Request, exc: RequestValidationError
) -> JSONResponse:
    request.state.error_code = "validation_error"
    return JSONResponse(
        status_code=422,
        content=error_payload(
            "validation_error",
            "Request validation failed",
            _validation_error_details(exc),
        ),
    )
