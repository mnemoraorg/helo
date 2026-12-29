from fastapi import FastAPI

from .v1 import router as v1_router


def register_routes(app: FastAPI) -> None:
    app.include_router(v1_router)
