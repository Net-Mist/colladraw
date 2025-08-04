"""Proxy server for handling requests to the runners."""

import httpx
from fastapi import FastAPI, HTTPException, Request

from back.file_storage import load_file, save_file, setup_file_storage
from colladraw_py.domain import RunnerStatus
from colladraw_py.infra.logging import get_logger
import traceback

logger = get_logger("proxy")


def set_proxy_endpoints(app: FastAPI, runner_statuses: list[RunnerStatus]) -> None:
    # Runner Proxy Endpoints
    # The proxy redirect the call to the model, running on  a runner.
    # The, it saves the result so it can be fetched using the file_storage service

    # check that the file storage is correctly setup
    setup_file_storage()

    @app.api_route("/infer/{path}", methods=["POST"])
    async def proxy_to_runner(request: Request, path: str) -> str:
        # Find a healthy runner
        healthy_runners = [runner for runner in runner_statuses if runner.healthy and runner.serve_model(path)]
        if not healthy_runners:
            logger.error(f"No healthy runner available for model {path}. Available runners: {runner_statuses}")
            raise HTTPException(
                status_code=503,
                detail=f"No healthy runner available for model {path}. Available runners: {runner_statuses}",
            )
        runner_url = healthy_runners[0].url

        # If a field in the body refers to a file of the file storage service,
        # it should be replaced with the file content
        form_data = await request.form()
        new_form_data = {}
        new_form_files = {}
        for key, value in form_data.items():
            # TODO check the value with a regex like https?://[^/]+/files/
            if isinstance(value, str) and value.startswith("http"):
                # Fetch the file content from the file storage service
                logger.info(f"Fetching file from {value} for key {key}")
                new_form_files[key] = load_file(value.split("/files/")[-1])
            else:
                new_form_data[key] = value
                continue

        # Forward request to runner
        # async with httpx.AsyncClient(timeout=30.0) as client:
        async with httpx.AsyncClient(timeout=600.0) as client:
            logger.info(f"Forwarding request to runner {runner_url} for model {path}")
            logger.info(f"Request data: {new_form_data}, files: {new_form_files}")
            try:
                response = await client.request(
                    method=request.method,
                    url=f"{runner_url}/infer/{path}",
                    params=dict(request.query_params),
                    data=new_form_data,
                    files=new_form_files,
                )

                # if response contains a file, save it using the file storage service
                # else return the response as is
                content_type: str = response.headers.get("Content-Type", "").strip().lower()
                if content_type in ["image/png", "image/jpeg"]:
                    # Save the file using the file storage service
                    filename_stem = f"result_{path.replace('/', '_')}"
                    filename_suffix = "result.png" if content_type == "image/png" else "result.jpg"
                    filename = f"{filename_stem}.{filename_suffix}"
                    content = response.content
                    unique_filename = save_file(filename, content)
                else:
                    raise HTTPException(
                        status_code=400,
                        detail=f"Unsupported content type: {content_type}. Expected image/png or image/jpeg.",
                    )

                return f"/files/{unique_filename}"
            except httpx.RequestError as e:
                logger.error(f"Request to runner {runner_url} failed: {str(e)}")
                logger.error(traceback.format_exc())
                raise HTTPException(status_code=502, detail=f"Runner request failed: {str(e)}") from e
