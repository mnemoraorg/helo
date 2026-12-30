import logging

_LOG_FORMAT = "%(levelname)s %(name)s %(message)s"


def configure_logging() -> None:
    root_logger = logging.getLogger()
    app_logger = logging.getLogger("helo.api")

    if not root_logger.handlers and not app_logger.handlers:
        handler = logging.StreamHandler()
        handler.setFormatter(logging.Formatter(_LOG_FORMAT))
        app_logger.addHandler(handler)

    app_logger.setLevel(logging.INFO)
