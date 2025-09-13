# Backend of Colladraw

Written in Rust

The goal of this new backend is to replace both the python backend, but also the SpaceTimeDB that handle state sharing between clients.

It has 3 main components:
- A file storage, with 2 basic endpoints: a POST route `/upload` and a GET route `/files/{filename}`
- A model proxy: a POST route `/infer/{path}` that 
  - receive a request encoded as a form
  - replace the paths of file managed by the file store by the actual content
  - send the new request to a runner that support the model
  - If the response of the runner is a file, then save it in the filestore and forward its path to the client
- A state synchronisation component, that open a websocket connection for each client and share the state of the graph

This backend will also be responsible to ping the runners to check that they stay alive and query the list of model they supports

## Technical specs

- Async stack: Tokio
- Web framework: Axum
- Database framework : SQLx (to get Compile-time verification without an ORM)

### Implementation details

#### SQLx

- sqlx-cli is required to generate the file to work offline `cargo install sqlx-cli`
- `cargo sqlx prepare` to generate the file to work offline