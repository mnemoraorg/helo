from fastapi import FastAPI

from config import get_settings
from routes import register_routes


def create_app() -> FastAPI:
    settings = get_settings()
    app = FastAPI(title=settings.app_name)
    register_routes(app)
    return app


app = create_app()
