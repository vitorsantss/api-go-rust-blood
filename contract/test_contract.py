import json
import os
import unittest
import urllib.error
import urllib.request

BASE_URL = os.environ.get("BASE_URL", "http://127.0.0.1:8081")
MISSING_ID = 999_999_999


def call(method, path, body=None):
    request = urllib.request.Request(
        BASE_URL + path,
        data=body.encode() if body is not None else None,
        method=method,
        headers={"content-type": "application/json"},
    )
    try:
        response = urllib.request.urlopen(request, timeout=5)
    except urllib.error.HTTPError as error:
        response = error
    with response:
        return response.status, response.headers.get_content_type(), response.read()


class ContractTest(unittest.TestCase):
    def create(self, name):
        status, content_type, body = call("POST", "/users", json.dumps({"name": name}))
        self.assertEqual((status, content_type), (201, "application/json"))
        return json.loads(body)

    def assert_error(self, expected_status, method, path, body=None):
        status, content_type, raw = call(method, path, body)
        self.assertEqual((status, content_type), (expected_status, "application/json"), raw)
        payload = json.loads(raw)
        self.assertEqual(list(payload), ["error"])
        self.assertIsInstance(payload["error"], str)
        self.assertTrue(payload["error"])

    def test_create_returns_the_user(self):
        user = self.create("Ada")
        self.assertEqual(set(user), {"id", "name"})
        self.assertIsInstance(user["id"], int)
        self.assertEqual(user["name"], "Ada")

    def test_create_trims_the_name(self):
        self.assertEqual(self.create("  Ada  ")["name"], "Ada")

    def test_name_is_stored_literally(self):
        for name in ["Conceição 🦎", 'aspas " e \\ barra', "x'); DROP TABLE users;--"]:
            with self.subTest(name=name):
                user = self.create(name)
                status, _, body = call("GET", f"/users/{user['id']}")
                self.assertEqual(status, 200)
                self.assertEqual(json.loads(body), user)
                self.assertEqual(user["name"], name)

    def test_create_refuses_invalid_input(self):
        bodies = ["", "{", '{"name":', "{}", "[]", "null", '{"name":null}', '{"name":1}', '{"name":""}', '{"name":"  "}', '{"name":"Ada"} x']
        for body in bodies:
            with self.subTest(body=body):
                self.assert_error(400, "POST", "/users", body)

    def test_get_returns_the_user(self):
        user = self.create("Grace")
        status, content_type, body = call("GET", f"/users/{user['id']}")
        self.assertEqual((status, content_type), (200, "application/json"))
        self.assertEqual(json.loads(body), user)

    def test_delete_removes_the_user(self):
        path = f"/users/{self.create('Linus')['id']}"
        status, _, body = call("DELETE", path)
        self.assertEqual((status, body), (204, b""))
        self.assert_error(404, "GET", path)
        self.assert_error(404, "DELETE", path)

    def test_missing_user_is_not_found(self):
        for method in ["GET", "DELETE"]:
            with self.subTest(method=method):
                self.assert_error(404, method, f"/users/{MISSING_ID}")

    def test_invalid_id_is_refused(self):
        for method in ["GET", "DELETE"]:
            for user_id in ["abc", "1.5", "99999999999999999999"]:
                with self.subTest(method=method, id=user_id):
                    self.assert_error(400, method, f"/users/{user_id}")


if __name__ == "__main__":
    unittest.main()
