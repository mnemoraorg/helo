import logging
from time import perf_counter

from starlette.types import ASGIApp, Message, Receive, Scope, Send

logger = logging.getLogger("helo.api.access")


def _state_value(scope: Scope, key: str) -> object:
    state = scope.get("state", {})
    if hasattr(state, "get"):
        return state.get(key)
    return None


def _level_for_status(status_code: int) -> int:
    if status_code >= 500:
        return logging.ERROR
    if status_code >= 400:
        return logging.WARNING
    return logging.INFO


class RequestLoggingMiddleware:
    def __init__(self, app: ASGIApp) -> None:
        self.app = app

    async def __call__(self, scope: Scope, receive: Receive, send: Send) -> None:
        if scope["type"] != "http":
            await self.app(scope, receive, send)
            return

        started_at = perf_counter()
        status_code: int | None = None

        async def send_with_status(message: Message) -> None:
            nonlocal status_code
            if message["type"] == "http.response.start":
                status_code = message["status"]
            await send(message)

        try:
            await self.app(scope, receive, send_with_status)
        except Exception:
            self._log_request(scope, status_code or 500, started_at, exception_escaping=True)
            raise

        self._log_request(scope, status_code or 500, started_at)

    def _log_request(
        self,
        scope: Scope,
        status_code: int,
        started_at: float,
        exception_escaping: bool = False,
    ) -> None:
        duration_ms = round((perf_counter() - started_at) * 1000, 2)
        error_code = _state_value(scope, "error_code")

        message = (
            f"request_id={_state_value(scope, 'request_id') or '-'} "
            f"method={scope.get('method', '-')} "
            f"path={scope.get('path', '-')} "
            f"status={status_code}"
        )
        if exception_escaping and not error_code:
            error_code = "internal_server_error"
        if error_code:
            message += f" error_code={error_code}"
        message += f" duration_ms={duration_ms}"

        logger.log(_level_for_status(status_code), message)
