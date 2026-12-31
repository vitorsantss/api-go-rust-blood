package user

import (
	"context"
	"database/sql"
	"errors"
	"fmt"
)

var _ Repo = (*SQLiteRepo)(nil)

type SQLiteRepo struct{ db *sql.DB }

func NewSQLiteRepo(ctx context.Context, db *sql.DB) (*SQLiteRepo, error) {
	_, err := db.ExecContext(ctx, "CREATE TABLE IF NOT EXISTS users(id INTEGER PRIMARY KEY, name TEXT NOT NULL)")
	if err != nil {
		return nil, fmt.Errorf("migrate users: %w", err)
	}
	return &SQLiteRepo{db: db}, nil
}

func (r *SQLiteRepo) Find(ctx context.Context, id int64) (User, error) {
	var u User
	err := r.db.QueryRowContext(ctx, "SELECT id, name FROM users WHERE id = ?", id).Scan(&u.ID, &u.Name)
	if errors.Is(err, sql.ErrNoRows) {
		return User{}, ErrNotFound
	}
	if err != nil {
		return User{}, fmt.Errorf("find user %d: %w", id, err)
	}
	return u, nil
}

func (r *SQLiteRepo) Create(ctx context.Context, name string) (User, error) {
	u := User{Name: name}
	err := r.db.QueryRowContext(ctx, "INSERT INTO users(name) VALUES(?) RETURNING id", name).Scan(&u.ID)
	if err != nil {
		return User{}, fmt.Errorf("create user: %w", err)
	}
	return u, nil
}

func (r *SQLiteRepo) Delete(ctx context.Context, id int64) error {
	result, err := r.db.ExecContext(ctx, "DELETE FROM users WHERE id = ?", id)
	if err != nil {
		return fmt.Errorf("delete user %d: %w", id, err)
	}
	affected, err := result.RowsAffected()
	if err != nil {
		return fmt.Errorf("delete user %d: %w", id, err)
	}
	if affected == 0 {
		return ErrNotFound
	}
	return nil
}
