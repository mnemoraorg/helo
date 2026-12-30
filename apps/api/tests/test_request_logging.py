import logging

from fastapi.testclient import TestClient

from main import create_app


def _access_records(caplog):
    return [record for record in caplog.records if record.name == "helo.api.access"]


def test_successful_request_is_logged(caplog) -> None:
    caplog.set_level(logging.INFO, logger="helo.api.access")
    client = TestClient(create_app())

    response = client.get("/api/v1/health", headers={"X-Request-ID": "test-request-id"})

    assert response.status_code == 200
    records = _access_records(caplog)
    assert len(records) == 1
    assert records[0].levelno == logging.INFO
    message = records[0].getMessage()
    assert "request_id=test-request-id" in message
    assert "method=GET" in message
    assert "path=/api/v1/health" in message
    assert "status=200" in message
    assert "duration_ms=" in message


def test_client_error_is_logged_with_error_code(caplog) -> None:
    caplog.set_level(logging.INFO, logger="helo.api.access")
    client = TestClient(create_app())

    response = client.get("/api/v1/not-found")

    assert response.status_code == 404
    records = _access_records(caplog)
    assert len(records) == 1
    assert records[0].levelno == logging.WARNING
    message = records[0].getMessage()
    assert f"request_id={response.headers['x-request-id']}" in message
    assert "status=404" in message
    assert "error_code=not_found" in message


def test_validation_error_is_logged_without_input_value(caplog) -> None:
    caplog.set_level(logging.INFO, logger="helo.api.access")
    app = create_app()

    @app.get("/test-validation")
    def validation_probe(limit: int) -> dict[str, int]:
        return {"limit": limit}

    client = TestClient(app)

    response = client.get("/test-validation", params={"limit": "not-an-integer"})

    assert response.status_code == 422
    records = _access_records(caplog)
    assert len(records) == 1
    assert records[0].levelno == logging.WARNING
    message = records[0].getMessage()
    assert "status=422" in message
    assert "error_code=validation_error" in message
    assert "not-an-integer" not in message


def test_unhandled_error_is_logged_without_exception_details(caplog) -> None:
    caplog.set_level(logging.INFO, logger="helo.api.access")
    app = create_app()

    @app.get("/test-error")
    def error_probe() -> None:
        raise RuntimeError("sensitive implementation detail")

    client = TestClient(app, raise_server_exceptions=False)

    response = client.get("/test-error")

    assert response.status_code == 500
    records = _access_records(caplog)
    assert len(records) == 1
    assert records[0].levelno == logging.ERROR
    message = records[0].getMessage()
    assert "status=500" in message
    assert "error_code=internal_server_error" in message
    assert "sensitive implementation detail" not in message

    request_id = response.headers["x-request-id"]
    assert f"request_id={request_id}" in message
    exception_records = [record for record in caplog.records if record.name == "helo.api"]
    assert any(f"request_id={request_id}" in record.getMessage() for record in exception_records)


def test_query_string_is_not_logged(caplog) -> None:
    caplog.set_level(logging.INFO, logger="helo.api.access")
    client = TestClient(create_app())

    response = client.get("/api/v1/health", params={"token": "secret-value"})

    assert response.status_code == 200
    records = _access_records(caplog)
    assert len(records) == 1
    message = records[0].getMessage()
    assert "path=/api/v1/health" in message
    assert "token" not in message
    assert "secret-value" not in message
