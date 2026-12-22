from __future__ import annotations

from fastapi import FastAPI
from fastapi.testclient import TestClient

from app.build_info import get_build_info
from app.security import LocalOriginGuard


def _guarded_client() -> TestClient:
    app = FastAPI()
    app.add_middleware(LocalOriginGuard)

    @app.get("/health")
    async def health():
        return {"status": "ok"}

    return TestClient(app)


def test_loopback_same_origin_request_is_allowed_and_headers_are_added():
    response = _guarded_client().get(
        "/health",
        headers={
            "Host": "127.0.0.1:80",
            "Origin": "http://127.0.0.1",
            "Sec-Fetch-Site": "same-origin",
        },
    )
    assert response.status_code == 200
    assert response.json() == {"status": "ok"}
    assert response.headers["x-content-type-options"] == "nosniff"
    assert response.headers["x-frame-options"] == "DENY"
    assert response.headers["referrer-policy"] == "no-referrer"


def test_non_loopback_host_is_rejected_with_problem_details():
    response = _guarded_client().get("/health", headers={"Host": "example.com"})
    assert response.status_code == 403
    assert response.headers["content-type"].startswith("application/problem+json")
    assert response.json()["status"] == 403


def test_cross_origin_header_is_rejected():
    response = _guarded_client().get(
        "/health",
        headers={"Host": "127.0.0.1:80", "Origin": "http://attacker.example"},
    )
    assert response.status_code == 403


def test_cross_site_fetch_is_rejected_even_with_loopback_host():
    response = _guarded_client().get(
        "/health",
        headers={"Host": "127.0.0.1:80", "Sec-Fetch-Site": "cross-site"},
    )
    assert response.status_code == 403


def test_same_origin_referer_is_allowed():
    response = _guarded_client().get(
        "/health",
        headers={"Host": "127.0.0.1:80", "Referer": "http://127.0.0.1/source/page"},
    )
    assert response.status_code == 200


def test_build_info_uses_project_version_and_schema_version():
    info = get_build_info()
    assert info["product"] == "MNA Studio"
    assert info["version"] == "0.2.0"
    assert info["schema_version"] == 1
    assert "commit" in info and "dirty" in info


def test_versioned_health_route_and_legacy_health_share_build_version():
    from app.main import app

    client = TestClient(app)
    headers = {"Host": "127.0.0.1:80"}
    versioned = client.get("/api/v1/system/health", headers=headers)
    legacy = client.get("/api/health", headers=headers)
    assert versioned.status_code == legacy.status_code == 200
    assert versioned.json()["version"] == legacy.json()["version"] == "0.2.0"
    assert versioned.json()["schema_version"] == 1
