package main

import (
	"context"
	"database/sql"
	"log"
	"net/http"
	"time"

	_ "github.com/mattn/go-sqlite3"

	"example.com/api/internal/user"
)

func main() {
	if err := run(); err != nil {
		log.Fatal(err)
	}
}

func run() error {
	db, err := sql.Open("sqlite3", "users.db")
	if err != nil {
		return err
	}
	defer db.Close()

	repo, err := user.NewSQLiteRepo(context.Background(), db)
	if err != nil {
		return err
	}
	server := &http.Server{
		Addr:              "127.0.0.1:8081",
		Handler:           user.NewHandler(user.NewService(repo)).Routes(),
		ReadHeaderTimeout: 5 * time.Second,
	}
	return server.ListenAndServe()
}
