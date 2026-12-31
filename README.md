# API em Go, Rust, Blood e Haskell

A mesma API de usuários, com a mesma arquitetura em camadas e SQLite, escrita em linguagens imperativas (Go, Rust e Blood) e declarativas (Haskell) para comparar como cada uma organiza dependências, erros e contratos.

> A [Blood](https://github.com/anomalyco/blood) está em pré-alpha. Este repositório é material de estudo, não de produção.

## Contrato

Cada linguagem resolve a API do seu jeito. O que é igual em todas é o que se vê de fora:

| Método | Rota | Sucesso | Erro |
|---|---|---|---|
| `POST` | `/users` | 201 com o usuário | 400 se o corpo ou o nome for inválido |
| `GET` | `/users/{id}` | 200 com o usuário | 400 se o id for inválido, 404 se não existir |
| `DELETE` | `/users/{id}` | 204 sem corpo | 400 se o id for inválido, 404 se não existir |

- Usuário: `{"id": 1, "name": "Ada"}`. O nome é gravado sem espaços nas pontas.
- Erro: `{"error": "mensagem"}`. O texto da mensagem pode variar entre as linguagens.
- SQLite: mesma tabela, `journal_mode=WAL`, `synchronous=NORMAL` e `busy_timeout` de 5 segundos.

`contract/` tem uma suíte única de testes HTTP. Este comando compila cada API, sobe com um banco temporário e roda os mesmos testes:

```sh
python3 contract/run.py          # todas
python3 contract/run.py go rust  # só algumas
```

## Como rodar

| Pasta | Comando | Porta | Precisa de |
|---|---|---|---|
| `go-api` | `go run ./cmd/api` | 8081 | Go 1.27 e um compilador C |
| `rust-api` | `cargo run` | 8082 | Rust 1.100 |
| `blood-api` | `blood run` | 8083 | Blood 0.0.28 e Clang 16+ |
| `haskell-api` | `cabal run` | 8086 | GHC 9.4 e Cabal 3.8 |

Versões usadas nos testes. Outras podem funcionar. As variáveis `PORT` e `DATABASE_PATH` trocam a porta e o arquivo do banco.

```sh
curl -X POST localhost:8081/users -H 'content-type: application/json' -d '{"name":"Ada"}'
curl localhost:8081/users/1
```

Testes de cada projeto: `go test ./...`, `cargo test`, `blood test` e `cabal test`, cada um na sua pasta.

## Onde ler primeiro

A regra de negócio é a mesma em todos estes arquivos:

1. `go-api/internal/user/service.go`
2. `rust-api/src/service.rs`
3. `blood-api/users.blood`
4. `haskell-api/src/User.hs`

O desenho da arquitetura está em `docs/arquitetura-go-rust-blood.excalidraw`. Abra em [excalidraw.com](https://excalidraw.com).

## O que muda entre elas

| | Go | Rust | Blood | Haskell |
|---|---|---|---|---|
| Linhas, sem testes | 235 | 226 | 114 | 169 |
| Contrato | interface implícita | trait com `impl` explícito | `service` com `layer` | registro de funções |
| Erro | valor de retorno | `Result` com `?` | `fails` na assinatura | `Either` |

Antes do contrato, cada uma das três primeiras seguia o padrão do próprio framework. Estas eram as respostas para a mesma entrada:

| | Go | Rust | Blood |
|---|---|---|---|
| JSON inválido | 422 | 400 | 422 |
| Campo `name` ausente | 400 | 422 | 422 |
| `/users/abc` | 400 | 400 | 404 |
| Linhas, sem testes | 224 | 171 | 77 |

## Permissões da Blood

Os pacotes da Blood declaram o que podem acessar. O `http` pede rede, disco, relógio, aleatoriedade, agendador e execução de processos. Está tudo em `blood-api/package.blood`; leia antes de rodar.

## Benchmark

`benchmark/` tem quatro microbenchmarks em Blood, Rust, Go e Python: Mandelbrot, crivo, hash map e ordenação. `python3 run.py` compila e mede tudo no Linux x86-64. São medições de CPU em programas pequenos, não um ranking das linguagens.
