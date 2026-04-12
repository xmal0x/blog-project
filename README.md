# blog-project

## Структура
### blog-server
Основной сервер http + grpc

### blog-client
Клиентская библиотека для работы с сервером, используется в  blog-cli

### blog-cli
Утилита командной строки, для работы с сервером, используя библиотеку blog-client

### blog-wasm
Простой клиентский интерфейс для работы с сервером

## Начало работы
### Сервер
- создать .env и заполнить по аналогии с .env example
- запустить сервер 
```
сd blog-server
cargo run
```
### клиент на выбор
- для blog-cli 
перейти в папку и выполнить соотвествующую команду
- для blog-wasm
перейти в папку, собрать проект и запустить сервер например
```
cd blog-wasm
wasm-pack build --target web
python3 -m http.server
```

## Примеры использования
### Сервер http
```
// health
curl -i http://127.0.0.1:8080/api/public/health

// список всех постов
curl -i http://127.0.0.1:8080/api/public/posts

// получить пост с id 1
curl -i http://127.0.0.1:8080/api/public/posts/1

// регистрация
curl -X POST http://localhost:8080/api/public/register \
  -H "Content-Type: application/json" \
  -d '{"username": "john", "email": "user@example.com", "password": "secure123"}'
  
// логин
curl -s -X POST http://localhost:8080/api/public/login \
  -H "Content-Type: application/json" \
  -d '{"username": "john2", "password": "secure123"}'

// удаление поста с id 1
curl -X DELETE http://localhost:8080/api/protected/posts/1 \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $TOKEN"
```

### Сервер grpc
```
// логин
grpcurl -plaintext \
  -proto proto/blog.proto \
  -d '{"username":"john2","password":"secure123"}' \
  127.0.0.1:50051 blog.BlogService/Login

// список всех постов
grpcurl -plaintext \
  -proto proto/blog.proto \
  -d '{"limit":"10","offset":"0"}' \
  127.0.0.1:50051 blog.BlogService/ListPosts
  
// создание поста
grpcurl -plaintext \
  -proto proto/blog.proto \
  -H "authorization: Bearer YOUR_TOKEN" \
  -d '{"title":"Hello","content":"World"}' \
  127.0.0.1:50051 blog.BlogService/CreatePost
```

### Cli http
```
// регистрация
cargo run -- register --username john3 --email user3@example.com --password secure123

// логин
cargo run -- login --username john1 --password secure123

// создание поста
cargo run -- create --title post_title --content post_content

// удаление поста с id 1
cargo run -- delete --id 1
```

### Cli grpc
```
// логин
cargo run -- --grpc login --username john2 --password secure123

// обновление поста с id 1
cargo run -- --grpc update --id 1 --title new_title --content new_content

// удаление поста с id 1
cargo run -- --grpc delete --id 1
```
