# Runner Management
import asyncio
import traceback

import httpx

from colladraw_py.domain import RunnerStatus, ServingModel
from colladraw_py.infra.logging import get_logger

logger = get_logger(__name__)


async def check_runner_health(runner_url: str) -> bool:
    try:
        async with httpx.AsyncClient(timeout=5.0) as client:
            response = await client.get(f"{runner_url}/health")
            if response.status_code != 200:
                logger.error(
                    f"Runner {runner_url} health check failed with status code {response.status_code}, message: "
                    f"{response.text}"
                )
                return False
            return True
    except httpx.ConnectError as e:
        logger.error(f"Runner {runner_url} is not reachable: {e}")
        return False
    except httpx.TimeoutException:
        logger.error(f"Runner {runner_url} health check timed out")
        return False
    except Exception as e:
        logger.error(f"Runner {runner_url} health check failed: {e}. Details: {traceback.format_exc()}")
        return False


async def check_runners_health(runner_urls: list[str]) -> list[bool]:
    async with asyncio.TaskGroup() as tg:
        tasks = [tg.create_task(check_runner_health(url)) for url in runner_urls]
    return [tasks[i].result() for i in range(len(tasks))]


async def update_runners_health(mutable_runner_statuses: list[RunnerStatus]) -> None:
    runner_urls = [runner.url for runner in mutable_runner_statuses]
    healthy_statuses = await check_runners_health(runner_urls)
    for i, status in enumerate(healthy_statuses):
        mutable_runner_statuses[i].healthy = status


class ModelQueryError(Exception):
    """Custom exception for model query errors."""

    pass


async def query_runner_models(runner_url: str) -> list[ServingModel] | None:
    async with httpx.AsyncClient(timeout=5.0) as client:
        try:
            response = await client.get(f"{runner_url}/models")
            if response.status_code == 200:
                return [ServingModel(**model) for model in response.json()]
            else:
                logger.error(f"Failed to fetch models from {runner_url}: {response.text}")
                return None
        except httpx.ConnectError as e:
            logger.error(f"Runner {runner_url} is not reachable: {e}")
            return None
        except httpx.TimeoutException:
            logger.error(f"Query to {runner_url} timed out")
            return None
        except Exception as e:
            logger.error(f"Error querying models from {runner_url}: {e}. Details: {traceback.format_exc()}")
            return None


async def query_runners_models(mutable_runner_statuses: list[RunnerStatus]) -> None:
    async with asyncio.TaskGroup() as tg:
        tasks = [tg.create_task(query_runner_models(runner.url)) for runner in mutable_runner_statuses]
    for i, task in enumerate(tasks):
        r = task.result()
        mutable_runner_statuses[i].models = r if r is not None else []
