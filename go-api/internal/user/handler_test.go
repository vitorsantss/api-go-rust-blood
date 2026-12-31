package user

import (
	"database/sql"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"

	_ "github.com/mattn/go-sqlite3"
)

func TestUserLifecycle(t *testing.T) {
	db, err := sql.Open("sqlite3", ":memory:")
	if err != nil {
		t.Fatal(err)
	}
	defer db.Close()
	db.SetMaxOpenConns(1)
	repo, err := NewSQLiteRepo(t.Context(), db)
	if err != nil {
		t.Fatal(err)
	}
	routes := NewHandler(NewService(repo)).Routes()

	steps := []struct {
		method, path, body string
		want               int
	}{
		{"POST", "/users", `{"name":"Ada"}`, http.StatusCreated},
		{"GET", "/users/1", "", http.StatusOK},
		{"POST", "/users", `{"name":"  "}`, http.StatusBadRequest},
		{"DELETE", "/users/1", "", http.StatusNoContent},
		{"GET", "/users/1", "", http.StatusNotFound},
	}
	for _, step := range steps {
		response := httptest.NewRecorder()
		routes.ServeHTTP(response, httptest.NewRequest(step.method, step.path, strings.NewReader(step.body)))
		if response.Code != step.want {
			t.Fatalf("%s %s: got %d, want %d", step.method, step.path, response.Code, step.want)
		}
	}
}
