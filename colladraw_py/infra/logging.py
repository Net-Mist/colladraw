import logging
import os

import coloredlogs

LOG_LEVEL = os.getenv("LOG_LEVEL", "INFO").upper()


coloredlogs.install(level=LOG_LEVEL)


def get_logger(name: str) -> logging.Logger:
    return logging.getLogger(name)
