"""Back of the server.

It has 2 responsibilities:
- storing and serving heavy data that don't fit in the DB (image, video)
- redirect call to runners

A runners is a server serving one or several DL models. They don't run on the same server
"""

import asyncio
from collections.abc import AsyncGenerator
from typing import Literal, NoReturn

from fastapi import FastAPI
from fastapi.concurrency import asynccontextmanager

from back.cors import configure_cors
from back.file_storage import set_file_storage_endpoints
from back.proxy import set_proxy_endpoints
from back.runner_manager import query_runners_models, update_runners_health
from colladraw_py.domain import RunnerStatus
from colladraw_py.infra.logging import get_logger

logger = get_logger("back")

RUNNERS = [
    "http://seb_us.animaj.local:8000",
    # "http://localhost:8000",
]


# global and mutable list to store the status of each runner
# The healthy status is updated periodically
global_runner_statuses = [RunnerStatus(url=url, healthy=False, models=[]) for url in RUNNERS]


@asynccontextmanager
async def lifespan(app: FastAPI) -> AsyncGenerator:
    global global_runner_statuses

    # Startup part
    logger.info("Query the runners to find which one are healthy")
    await update_runners_health(global_runner_statuses)
    logger.info("Query for the models served by the runners")
    await query_runners_models(global_runner_statuses)

    # Start the health checker task
    async def health_checker() -> NoReturn:
        while True:
            await asyncio.sleep(30)  # Check every 30 seconds
            await update_runners_health(global_runner_statuses)

    asyncio.create_task(health_checker())

    yield
    # Shutdown part
    for task in asyncio.all_tasks():
        task.cancel()


app = FastAPI(title="File Server & Runner Proxy", lifespan=lifespan)
configure_cors(app)
set_file_storage_endpoints(app)
set_proxy_endpoints(app, global_runner_statuses)


@app.get("/runners/info")
async def runners_info() -> list[RunnerStatus]:
    global global_runner_statuses
    return global_runner_statuses


@app.get("/health")
async def health_check() -> Literal[True]:
    return True


if __name__ == "__main__":
    import uvicorn

    uvicorn.run(app, host="0.0.0.0", port=8001)
