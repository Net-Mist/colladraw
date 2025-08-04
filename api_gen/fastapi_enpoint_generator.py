from pathlib import Path

from colladraw_py.domain import ColladrawType, ServingModel


def sanitize_model_name(name: str) -> str:
    """Sanitize model name to be a valid Python identifier."""
    return name.replace("-", "_").replace(" ", "_").lower()


def to_fastapi_input_type(colladraw_type: ColladrawType) -> str:
    """Convert Colladraw type to FastAPI type."""
    if colladraw_type.value.endswith("_image"):
        return "fastapi.UploadFile"
    if colladraw_type.value == "text":
        return "Annotated[str, fastapi.Form()]"
    if colladraw_type.value == "integer":
        return "Annotated[int, fastapi.Form()]"
    if colladraw_type.value == "real":
        return "Annotated[float, fastapi.Form()]"
    if colladraw_type.value.endswith("mesh"):
        return "fastapi.UploadFile"
    raise ValueError(f"Unsupported Colladraw type: {colladraw_type.value}")


def to_fastapi_output_type(colladraw_type: ColladrawType) -> str:
    """Convert Colladraw type to FastAPI output type."""
    if colladraw_type.value.endswith("_image"):
        return "fastapi.responses.StreamingResponse"
    if colladraw_type.value == "text":
        return "str"
    if colladraw_type.value.endswith("mesh"):
        return "fastapi.responses.StreamingResponse"
    raise ValueError(f"Unsupported Colladraw type: {colladraw_type.value}")


def to_fastapi_signature(model: ServingModel, task_inference: bool) -> str:
    """Convert a ServingModel to a FastAPI signature string."""
    inputs = ", ".join(
        f"{name}: {to_fastapi_input_type(colladraw_type)}" for name, colladraw_type in model.inputs.items()
    )
    output = to_fastapi_output_type(model.output_type)
    function_name = sanitize_model_name(model.name)
    if task_inference:
        inputs += ", background_tasks: fastapi.BackgroundTasks"
        function_name += "_async"
        output = "str"  # For async tasks, we return the job ID as a string
    return f"async def {function_name}({inputs},) -> {output}:\n"


def to_fastapi_decorator(model: ServingModel, task_inference: bool) -> str:
    """Convert a ServingModel to a FastAPI decorator string."""
    function_name = sanitize_model_name(model.name)
    if task_inference:
        return f"@app.post('/async_infer/{function_name}')\n"
    else:
        return f"@app.post('/infer/{function_name}')\n"


def to_data_preprocessing_code(model: ServingModel) -> str:
    """Generate data preprocessing code for the model."""
    preprocessing_code = ""
    for name, colladraw_type in model.inputs.items():
        if colladraw_type.value.endswith("_image"):
            preprocessing_code += f"{name}_processed = await upload_file_to_image({name})\n"
        elif colladraw_type in {ColladrawType.TEXT, ColladrawType.INTEGER, ColladrawType.REAL}:
            preprocessing_code += f"{name}_processed = {name}\n"
        elif colladraw_type.value.endswith("mesh"):
            preprocessing_code += f"{name}_processed = await upload_file_to_path({name})\n"
        else:
            raise ValueError(f"Unsupported Colladraw type for preprocessing: {colladraw_type.value}")
    return preprocessing_code


def to_data_postprocessing_code(model: ServingModel) -> str:
    """Generate data postprocessing code for the model."""
    postprocessing_code = ""
    colladraw_type = model.output_type
    if colladraw_type.value.endswith("_image") or colladraw_type.value.endswith("mesh"):
        postprocessing_code = "return result_to_streaming_response(result)\n"
    elif colladraw_type.value == "text":
        postprocessing_code = "return result\n"
    else:
        raise ValueError(f"Unsupported Colladraw type for postprocessing: {colladraw_type.value}")
    return postprocessing_code


def to_model_inference_function_input(model: ServingModel) -> str:
    """Generate a function input signature for the model."""
    inputs = ", ".join(colladraw_type.to_python_type() for _, colladraw_type in model.inputs.items())
    return f"[{inputs}]"


def to_builder_signature(model: ServingModel) -> str:
    """Generate a builder signature for the model."""
    inputs = to_model_inference_function_input(model)
    output = model.output_type.to_python_type()
    return (
        f"def build_{sanitize_model_name(model.name)}_endpoint"
        f"(app: fastapi.FastAPI, model_inference: Callable[{inputs}, {output}],) -> None:\n"
    )


def to_model_inference_call(model: ServingModel) -> str:
    """Generate a model inference call for the model."""
    inputs = ", ".join(name + "_processed" for name in model.inputs.keys())
    return f"result = model_inference({inputs})\n"


def to_background_task_creation(model: ServingModel) -> str:
    """Generate a background task creation for the model."""
    inputs = ", ".join(name + "_processed" for name in model.inputs.keys())
    return (
        "# start job in background\n"
        "id = uuid.uuid4()\n"
        f'logger.info(f"Starting background job {{id}} for model {model.name}")\n'
        "background_tasks.add_task("
        f"run_model_in_background, model=model_inference, model_inputs=[{inputs}], job_id=str(id))\n"
        f"return str(id)\n"
    )


def pad(text: str, width: int) -> str:
    text = text.strip()
    text = text.replace("\n", "\n" + " " * width)
    if not text.endswith("\n"):
        text += "\n"
    return " " * width + text


def generate_fastapi_endpoints(models: list[ServingModel], output_path: Path) -> None:
    """Generate FastAPI endpoints based on the provided models."""
    with open(output_path, "w") as f:
        beginning = Path("api_gen/templates/start_model_infer.py.txt").read_text()
        task_status_endpoint_template = Path("api_gen/templates/task_status_endpoint.py.txt").read_text()
        f.write(beginning)
        f.write("\n\n")

        for model in models:
            f.write(to_builder_signature(model))
            f.write(pad(f'logger.info("create endpoints for {model.name}")', 4))

            # write basic inference endpoint
            f.write(pad(to_fastapi_decorator(model, False), 4))
            f.write(pad(to_fastapi_signature(model, False), 4))
            f.write(pad(to_data_preprocessing_code(model), 8))
            f.write(pad(to_model_inference_call(model), 8))
            f.write(pad(to_data_postprocessing_code(model), 8))
            f.write("\n")

            # write the task inference endpoint
            f.write(pad(to_fastapi_decorator(model, True), 4))
            f.write(pad(to_fastapi_signature(model, True), 4))
            f.write(pad(to_data_preprocessing_code(model), 8))
            f.write(pad(to_background_task_creation(model), 8))
            f.write("\n")

            f.write(pad(f'@app.get("/status/{sanitize_model_name(model.name)}/{{job_id}}")', 4))
            f.write(pad(task_status_endpoint_template, 4))
