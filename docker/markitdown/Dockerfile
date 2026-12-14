FROM python:3.12-slim

ENV PYTHONDONTWRITEBYTECODE=1 \
    PYTHONUNBUFFERED=1 \
    PIP_NO_CACHE_DIR=1

WORKDIR /app

RUN pip install --no-cache-dir \
        "markitdown[pdf]" \
        fastapi \
        "uvicorn[standard]" \
        python-multipart

COPY app.py /app/app.py

EXPOSE 8490

CMD ["uvicorn", "app:app", "--host", "0.0.0.0", "--port", "8490"]
