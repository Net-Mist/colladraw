alias s := start-db
alias p := publish
alias g := generate
alias d := start-dev-website
alias r := runner
alias b := start-backend
alias a := api_gen

# Start the spacetime database
start-db:
    spacetime start --data-dir spacetime_data

# Publish the server code to the DB
publish:
    spacetime publish --project-path server quickstart-chat

# Generate the client code bindings
generate:
    spacetime generate --lang typescript --out-dir front/src/lib/module_bindings --project-path server

start-backend:
    python -m back.app

start-dev-website:
    cd front && pnpm run dev --open

build_runner_docker:
    docker build -t colladraw/hf_runner:latest -f dockerfiles/runner.dockerfile .

run_runner_docker:
    docker run -it --rm \
    -p 8000:8000 \
    --device nvidia.com/gpu=all \
    -v $PWD:/workspace \
    -v /home/siooss/.cache/huggingface:/root/.cache/huggingface \
    --shm-size=20gb \
    colladraw/hf_runner:latest

runner:
    python -m  hf_runner.runner

api_gen:
    python -m api_gen.script
