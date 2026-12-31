# API em Go, Rust e Blood

A mesma API de usuários, com a mesma arquitetura em camadas e SQLite, escrita em três linguagens para comparar como cada uma organiza dependências, erros e contratos.

> A [Blood](https://github.com/anomalyco/blood) está em pré-alpha. Este repositório é material de estudo, não de produção.

## Rotas

| Método | Rota | Sucesso | Erro |
|---|---|---|---|
| `POST` | `/users` | 201 | 400 se o nome for vazio |
| `GET` | `/users/{id}` | 200 | 404 se não existir |
| `DELETE` | `/users/{id}` | 204 | 404 se não existir |

## Como rodar

| Pasta | Comando | Porta | Precisa de |
|---|---|---|---|
| `go-api` | `go run ./cmd/api` | 8081 | Go 1.27 e um compilador C |
| `rust-api` | `cargo run` | 8082 | Rust 1.100 |
| `blood-api` | `blood run` | 8083 | Blood 0.0.28 e Clang 16+ |

Versões usadas nos testes. Outras podem funcionar.

```sh
curl -X POST localhost:8081/users -H 'content-type: application/json' -d '{"name":"Ada"}'
curl localhost:8081/users/1
```

Testes: `go test ./...`, `cargo test` e `blood test`, cada um na sua pasta.

## Onde ler primeiro

A regra de negócio é a mesma nos três arquivos:

1. `go-api/internal/user/service.go`
2. `rust-api/src/service.rs`
3. `blood-api/users.blood`

O desenho da arquitetura está em `docs/arquitetura-go-rust-blood.excalidraw`. Abra em [excalidraw.com](https://excalidraw.com).

## O que muda entre elas

| | Go | Rust | Blood |
|---|---|---|---|
| Linhas, sem testes | 224 | 171 | 77 |
| Contrato | interface implícita | trait com `impl` explícito | `service` com `layer` |
| Erro | valor de retorno | `Result` com `?` | `fails` na assinatura |
| JSON inválido | 422 | 400 | 422 |
| Campo `name` ausente | 400 | 422 | 422 |
| `/users/abc` | 400 | 400 | 404 |

## Permissões da Blood

Os pacotes da Blood declaram o que podem acessar. O `http` pede rede, disco, relógio, aleatoriedade, agendador e execução de processos. Está tudo em `blood-api/package.blood`; leia antes de rodar.

## Benchmark

`benchmark/` tem quatro microbenchmarks em Blood, Rust, Go e Python: Mandelbrot, crivo, hash map e ordenação. `python3 run.py` compila e mede tudo no Linux x86-64. São medições de CPU em programas pequenos, não um ranking das linguagens.
