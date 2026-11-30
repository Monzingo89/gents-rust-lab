"""Local pixel inspection/cropping. No paths, network, generation or inference."""

import io
import json
import resource
import sys
import warnings

from PIL import Image, ImageOps

MAX_BYTES = 8 * 1024 * 1024
Image.MAX_IMAGE_PIXELS = 4096 * 4096
warnings.simplefilter("error", Image.DecompressionBombWarning)


def transform(request: dict) -> dict:
    data = bytes.fromhex(request["source_hex"])
    if not data or len(data) > MAX_BYTES:
        raise ValueError("image exceeds byte budget")
    with Image.open(io.BytesIO(data), formats=["PNG", "JPEG", "WEBP"]) as source:
        source.load()
        image = ImageOps.exif_transpose(source)
        width, height = image.size
        if not 1 <= width <= 4096 or not 1 <= height <= 4096:
            raise ValueError("image dimensions exceed budget")
        result: dict[str, object] = {
            "source_width": width,
            "source_height": height,
            "orientation_applied": True,
            "model_calls": 0,
            "provider_cost_usd": 0,
        }
        if request["op"] == "inspect":
            return result
        if request["op"] != "crop":
            raise ValueError("unsupported pixel operation")
        box = request["box"]
        if set(box) != {"left", "top", "width", "height"} or any(
            type(value) is not int for value in box.values()
        ):
            raise ValueError("pixel box requires four exact integers")
        left, top, w, h = (box[key] for key in ("left", "top", "width", "height"))
        if (
            left < 0
            or top < 0
            or w < 1
            or h < 1
            or left + w > width
            or top + h > height
        ):
            raise ValueError("crop exceeds actual source pixels")
        cropped = image.crop((left, top, left + w, top + h)).convert("RGBA")
        # Recreate pixels to exclude input EXIF/GPS/text metadata from the crop.
        clean = Image.new("RGBA", cropped.size)
        clean.paste(cropped)
        output = io.BytesIO()
        clean.save(output, format="PNG")
        png = output.getvalue()
        if len(png) > MAX_BYTES:
            raise ValueError("crop exceeds byte budget")
        result.update(
            {
                "output_hex": png.hex(),
                "width": w,
                "height": h,
                "box": box,
                "operation": "pixel_crop",
                "semantic_identity_verified": False,
                "metadata_stripped": True,
            }
        )
        return result


if __name__ == "__main__":
    resource.setrlimit(resource.RLIMIT_CPU, (10, 10))
    resource.setrlimit(resource.RLIMIT_NOFILE, (64, 64))
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    try:
        raw = sys.stdin.buffer.read(18 * 1024 * 1024 + 1)
        if len(raw) > 18 * 1024 * 1024:
            raise ValueError("pixel request exceeds byte budget")
        print(
            json.dumps(
                {"ok": True, "result": transform(json.loads(raw))}, allow_nan=False
            )
        )
    except (
        ValueError,
        KeyError,
        TypeError,
        OSError,
        Image.DecompressionBombError,
        Image.DecompressionBombWarning,
    ):
        print(json.dumps({"ok": False, "error": "invalid bounded image or crop"}))
