from pathlib import Path
import tempfile

from fastapi import FastAPI, File, HTTPException, UploadFile
from markitdown import MarkItDown

app = FastAPI(title="MarkItDown API")
converter = MarkItDown(enable_plugins=False)


@app.get("/health")
def health() -> dict[str, str]:
    return {"status": "ok"}


@app.post("/process_file")
async def process_file(file: UploadFile = File(...)) -> dict[str, str]:
    suffix = Path(file.filename or "upload.bin").suffix or ".bin"
    payload = await file.read()
    if not payload:
        return {"markdown": ""}

    tmp_path: Path | None = None
    try:
        with tempfile.NamedTemporaryFile(delete=False, suffix=suffix) as handle:
            handle.write(payload)
            tmp_path = Path(handle.name)
        result = converter.convert(str(tmp_path))
        return {"markdown": result.text_content or ""}
    except Exception as exc:  # pragma: no cover - surfaced as HTTP 422
        raise HTTPException(status_code=422, detail=f"MarkItDown conversion failed: {exc}") from exc
    finally:
        if tmp_path is not None:
            tmp_path.unlink(missing_ok=True)
