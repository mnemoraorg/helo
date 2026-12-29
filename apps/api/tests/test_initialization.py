from fastapi.testclient import TestClient

from main import create_app


def test_health_check_includes_request_id() -> None:
    client = TestClient(create_app())

    response = client.get("/api/v1/health")

    assert response.status_code == 200
    assert response.json() == {"status": "ok"}
    assert response.headers["x-request-id"]


def test_request_id_is_preserved() -> None:
    client = TestClient(create_app())

    response = client.get("/api/v1/health", headers={"X-Request-ID": "test-request-id"})

    assert response.status_code == 200
    assert response.headers["x-request-id"] == "test-request-id"


def test_invalid_incoming_request_id_is_not_reused() -> None:
    client = TestClient(create_app())

    response = client.get("/api/v1/health", headers={"X-Request-ID": "not safe"})

    assert response.status_code == 200
    assert response.headers["x-request-id"] != "not safe"


def test_unknown_route_uses_consistent_error_shape() -> None:
    client = TestClient(create_app())

    response = client.get("/api/v1/not-found")

    assert response.status_code == 404
    assert response.json() == {
        "error": {
            "code": "not_found",
            "message": "Not Found",
        }
    }
    assert response.headers["x-request-id"]


def test_validation_error_uses_consistent_error_shape() -> None:
    app = create_app()

    @app.get("/test-validation")
    def validation_probe(limit: int) -> dict[str, int]:
        return {"limit": limit}

    client = TestClient(app)

    response = client.get("/test-validation", params={"limit": "not-an-integer"})

    assert response.status_code == 422
    body = response.json()
    assert body["error"]["code"] == "validation_error"
    assert body["error"]["message"] == "Request validation failed"
    assert body["error"]["details"][0]["loc"] == ["query", "limit"]
    assert "input" not in body["error"]["details"][0]


def test_unhandled_error_does_not_expose_details() -> None:
    app = create_app()

    @app.get("/test-error")
    def error_probe() -> None:
        raise RuntimeError("sensitive implementation detail")

    client = TestClient(app, raise_server_exceptions=False)

    response = client.get("/test-error")

    assert response.status_code == 500
    assert response.json() == {
        "error": {
            "code": "internal_server_error",
            "message": "Internal server error",
        }
    }
    assert "sensitive implementation detail" not in response.text
