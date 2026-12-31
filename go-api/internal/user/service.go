package user

import (
	"context"
	"errors"
	"strings"
)

var (
	ErrNotFound    = errors.New("user not found")
	ErrInvalidName = errors.New("name is required")
)

type User struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

type Repo interface {
	Find(ctx context.Context, id int64) (User, error)
	Create(ctx context.Context, name string) (User, error)
	Delete(ctx context.Context, id int64) error
}

type Service struct{ repo Repo }

func NewService(repo Repo) *Service { return &Service{repo: repo} }

func (s *Service) Get(ctx context.Context, id int64) (User, error) { return s.repo.Find(ctx, id) }

func (s *Service) Create(ctx context.Context, name string) (User, error) {
	name = strings.TrimSpace(name)
	if name == "" {
		return User{}, ErrInvalidName
	}
	return s.repo.Create(ctx, name)
}

func (s *Service) Delete(ctx context.Context, id int64) error { return s.repo.Delete(ctx, id) }
