from functools import lru_cache

from pydantic import Field, SecretStr
from pydantic_settings import BaseSettings, SettingsConfigDict


class Settings(BaseSettings):
    model_config = SettingsConfigDict(env_file=".env", extra="ignore")

    app_name: str = "helo-api"
    environment: str = "development"

    database_url: SecretStr | None = None

    google_client_id: str = ""
    google_client_secret: SecretStr | None = None
    google_refresh_token: SecretStr | None = None

    openrouter_api_key: SecretStr | None = None
    classifier_model: str = ""
    agent_model: str = ""

    poll_interval_seconds: int = Field(default=30, gt=0)


@lru_cache
def get_settings() -> Settings:
    return Settings()
