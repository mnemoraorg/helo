from fastapi import FastAPI

from config import get_settings
from core import configure_logging
from ext import register_exception_handlers, register_middleware
from routes import register_routes


def create_app() -> FastAPI:
    settings = get_settings()
    configure_logging()
    app = FastAPI(title=settings.app_name)

    register_middleware(app)
    register_exception_handlers(app)
    register_routes(app)

    return app


app = create_app()
