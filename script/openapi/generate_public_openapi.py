#!/usr/bin/env python3
"""Build the public ArtCraft OpenAPI spec from a local docs-cli export.

The export is not tracked: it contains internal routes. Only the generated
``frontend/api.json`` is committed.

Manual refresh. Run the docs-cli from a directory outside both repositories,
then render from the repository root:

    SQLX_OFFLINE=true cargo run --manifest-path /path/to/artcraft-services/Cargo.toml --bin docs-cli
    cd /path/to/artcraft && python3 script/openapi/generate_public_openapi.py --input /path/to/export.json

``--check`` takes no export. It re-runs the overlay on the committed file and
fails if the output differs, and it checks the public invariants. It shows the
overlay is stable. It cannot show the committed file matches a live export.
"""

import argparse
import copy
import json
import re
import sys
from pathlib import Path
from typing import Dict, Iterable, List, Optional, Set

REPO_ROOT = Path(__file__).resolve().parents[2]
PUBLIC_PATH = REPO_ROOT / "frontend" / "api.json"

PUBLIC_SPEC_VERSION = "1.0.0"
CLOUDFLARE_RESPONSE = "CloudflareError1010"

HTTP_METHODS = ("get", "post", "put", "patch", "delete", "head", "options", "trace")

CLOUDFLARE_1010 = (
    "Cloudflare answers 403 error 1010 before the API key is checked for some "
    "library-default User-Agents, including Python urllib's. "
    "The body is not the JSON error envelope."
)

MISSING_USER_AGENT = (
    "A missing or empty User-Agent is not the verified 1010 block. "
    "Send a descriptive User-Agent on every request."
)

EMAIL_PATTERN = re.compile(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}")


def main(argv: List[str]) -> int:
    """Write the public spec from an export, or validate the committed file."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--input",
        type=Path,
        help="local docs-cli export to render into frontend/api.json",
    )
    parser.add_argument(
        "--check",
        action="store_true",
        help="validate the committed frontend/api.json without an export",
    )
    args = parser.parse_args(argv)
    if args.check:
        if args.input is not None:
            parser.error("--check takes no --input")
        return _check_committed()
    if args.input is None:
        parser.error("pass --input with a local export, or --check")
    rendered = render_public_document(args.input)
    PUBLIC_PATH.write_text(rendered, encoding="utf-8", newline="\n")
    print(f"wrote {PUBLIC_PATH.relative_to(REPO_ROOT)}")
    return 0


def render_public_document(source_path: Path) -> str:
    """Return the public spec as UTF-8 JSON with a trailing newline."""
    upstream = json.loads(source_path.read_text(encoding="utf-8"))
    return _render(build_public_spec(upstream))


def _render(spec: dict) -> str:
    """Check invariants, then serialise."""
    assert_public_invariants(spec)
    return json.dumps(spec, indent=2, ensure_ascii=False) + "\n"


def build_public_spec(upstream: dict) -> dict:
    """Copy the export's paths and schemas and apply the public overlay."""
    spec = {
        "openapi": upstream["openapi"],
        "info": public_info(),
        "servers": public_servers(),
        "paths": copy.deepcopy(public_paths(upstream["paths"])),
        "components": {
            "responses": {
                **copy.deepcopy(upstream["components"].get("responses") or {}),
                CLOUDFLARE_RESPONSE: cloudflare_response(),
            },
            "requestBodies": copy.deepcopy(upstream["components"].get("requestBodies") or {}),
            "securitySchemes": {API_KEY_SCHEME: api_key_scheme()},
            "schemas": copy.deepcopy(upstream["components"]["schemas"]),
        },
        "x-artcraft-generator": {
            "command": "python3 script/openapi/generate_public_openapi.py --input <export>",
        },
    }
    annotate_operations(spec)
    normalize_path_parameters(spec)
    image_estimate_uses_image_modes(spec)
    omnigen_video_output_format(spec)
    prune_schemas(spec)
    normalize_multipart_binary_fields(spec)
    binary_only_on_file_fields(spec)
    omni_api_requires_api_key(spec)
    oneof_to_anyof(spec)
    return spec


API_KEY_SCHEME = "apiKey"


def api_key_scheme() -> dict:
    """The API key the Omni API reads from the Authorization header today."""
    return {
        "type": "http",
        "scheme": "bearer",
        "bearerFormat": "artcraft_api",
        "description": (
            "ArtCraft API key in the Authorization header. Accepted forms are "
            "`Bearer <key>`, `Key <key>`, and the bare key."
        ),
    }


def omni_api_requires_api_key(spec: dict) -> None:
    """Declare the credentials each Omni route accepts today.

    Each ``/v1/omni_api/*`` handler calls the API-key user lookup on the
    Authorization header and nothing else. Each ``/v1/omni_gen/generate/*``
    handler accepts an API key in the Authorization header or the website
    ``session`` cookie.
    """
    spec["components"]["securitySchemes"][SESSION_COOKIE_SCHEME] = session_cookie_scheme()
    spec["components"]["securitySchemes"][MCP_SESSION_SCHEME] = mcp_session_scheme()
    for path, operations in spec["paths"].items():
        if path in MCP_SESSION_HEADER_ROUTES:
            requirement = [{MCP_SESSION_SCHEME: []}]
        elif path in API_OR_SESSION_ROUTES:
            requirement = [{API_KEY_SCHEME: []}, {SESSION_COOKIE_SCHEME: []}]
        elif path.startswith("/v1/omni_api/"):
            requirement = [{API_KEY_SCHEME: []}]
        elif path.startswith("/v1/omni_gen/generate/"):
            requirement = [{API_KEY_SCHEME: []}, {SESSION_COOKIE_SCHEME: []}, {MCP_SESSION_SCHEME: []}]
        else:
            continue
        for method, operation in operations.items():
            if method in HTTP_METHODS and isinstance(operation, dict):
                operation["security"] = requirement


SESSION_COOKIE_SCHEME = "sessionCookie"


MCP_SESSION_SCHEME = "mcpSession"
MCP_SESSION_HEADER_ROUTES = ("/v1/mcp/session/refresh", "/v1/mcp/session/revoke")
# Handlers call require_api_or_web_session: API key in Authorization, or the session cookie.
API_OR_SESSION_ROUTES = (
    "/v1/mcp/session/create",
    "/v1/mcp/session/list",
    "/v1/mcp/session/{token}/delete",
)


def mcp_session_scheme() -> dict:
    """The MCP private session token the refresh and revoke handlers read from Authorization."""
    return {
        "type": "http",
        "scheme": "bearer",
        "bearerFormat": "mcp_session",
        "description": "MCP private session token in the Authorization header.",
    }


def session_cookie_scheme() -> dict:
    """The website session cookie. The header wins when both are sent."""
    return {
        "type": "apiKey",
        "in": "cookie",
        "name": "session",
        "description": (
            "Website session cookie. Accepted by the omni-gen generate routes and the "
            "MCP session create, list, and delete routes."
        ),
    }


IMAGE_GENERATION_MODE = "ImageGenerationMode"


def image_estimate_uses_image_modes(spec: dict) -> None:
    """Point the image cost request at image modes, not the video enum.

    The export registers two Rust enums named ``GenerationMode``. The docs
    registry keeps the video one, so the image request was published with
    video modes. The image enum has ``text_to_image`` and ``image_edit``.
    """
    schemas = spec["components"]["schemas"]
    request = schemas.get("EstimateImageCostRequest")
    if not isinstance(request, dict):
        return
    mode = (request.get("properties") or {}).get("generation_mode")
    if not isinstance(mode, dict):
        return
    mode["$ref"] = f"#/components/schemas/{IMAGE_GENERATION_MODE}"
    schemas[IMAGE_GENERATION_MODE] = {
        "description": "Describes the type of image generation being requested.",
        "oneOf": [
            {
                "type": "object",
                "required": ["type"],
                "properties": {"type": {"type": "string", "enum": ["text_to_image"]}},
            },
            {
                "type": "object",
                "required": ["count", "type"],
                "properties": {
                    "count": {"type": "integer", "format": "int32", "minimum": 0},
                    "type": {"type": "string", "enum": ["image_edit"]},
                },
            },
        ],
    }


OMNIGEN_VIDEO_REQUEST = "OmniGenVideoCostAndGenerateRequest"
VIDEO_OUTPUT_FORMAT = "CommonVideoOutputFormat"


def omnigen_video_output_format(spec: dict) -> None:
    """Publish the optional ``output_format`` the OmniGen video request accepts.

    The Rust request (omni_gen_video_cost_and_generate_request.rs, field
    ``maybe_output_format`` serialised as ``output_format``) takes ``mp4`` or
    ``mov``, or nothing, and the export omitted it. The enum is
    ``CommonVideoOutputFormat`` (common_video_output_format.rs), serialised
    snake_case with ``mp4`` and ``mov``.
    """
    schemas = spec["components"]["schemas"]
    request = schemas.get(OMNIGEN_VIDEO_REQUEST)
    if not isinstance(request, dict):
        raise ValueError(f"{OMNIGEN_VIDEO_REQUEST} is missing from the export")
    request.setdefault("properties", {})["output_format"] = {
        "anyOf": [
            {"type": "null"},
            {
                "$ref": f"#/components/schemas/{VIDEO_OUTPUT_FORMAT}",
                "description": (
                    "Output container for Seedance 2.5 (including Ultra). Other models ignore it. "
                    "Use mp4 or mov (QuickTime). Omitted or null defaults to MP4."
                ),
            },
        ],
    }
    schemas[VIDEO_OUTPUT_FORMAT] = {
        "type": "string",
        "enum": ["mp4", "mov"],
        "description": (
            "Output video containers for generation. Unset options retain the provider default. "
            "Models without output-format support ignore this option."
        ),
    }


def oneof_to_anyof(spec: dict) -> None:
    """Publish every ``oneOf`` as ``anyOf``.

    The Rust enums are serde-untagged or tag-disjoint. An untagged enum takes
    the first variant that deserialises, so payloads can match more than one
    alternative, and ``oneOf`` rejects them. ``anyOf`` accepts exactly the
    payloads the server accepts, and for tag-disjoint enums it is the same set.
    """
    def visit(node):
        """Rename the key in every nested object and list."""
        if isinstance(node, dict):
            if "oneOf" in node:
                node["anyOf"] = node.pop("oneOf")
            for value in node.values():
                visit(value)
        elif isinstance(node, list):
            for item in node:
                visit(item)

    visit(spec)


def binary_only_on_file_fields(spec: dict) -> None:
    """Keep ``format: binary`` only on the file field of a multipart body.

    The export marks some text fields as binary (a UUID idempotency token, an
    engine category). In a multipart body only the file itself is binary, so
    the format is removed from every other property.
    """
    schemas = spec["components"]["schemas"]
    for root in _multipart_request_schemas(spec):
        name = schema_name(root["$ref"]) if "$ref" in root else None
        target = schemas.get(name, {}) if name else root
        for field, prop in (target.get("properties") or {}).items():
            if isinstance(prop, dict) and prop.get("format") == "binary" and field not in FILE_FIELD_NAMES:
                prop.pop("format")


FILE_FIELD_NAMES = ("file", "snapshot")


def public_info() -> dict:
    """Info block for the published spec. No personal contact."""
    return {
        "title": "ArtCraft API",
        "description": "\n\n".join((
            "Public HTTP API for ArtCraft generation and uploads.",
            CLOUDFLARE_1010,
            MISSING_USER_AGENT,
        )),
        "contact": {
            "name": "ArtCraft",
            "url": "https://discord.gg/artcraft",
        },
        "license": {
            "name": "Apache-2.0 OR MIT",
            "url": "https://github.com/storytold/artcraft/blob/main/LICENSE-APACHE",
        },
        "version": PUBLIC_SPEC_VERSION,
    }


def public_servers() -> List[dict]:
    """The base URLs the Omni API guide documents."""
    return [
        {"url": "https://api.storyteller.ai", "description": "Production"},
        {"url": "http://localhost:12345", "description": "Development"},
    ]


def public_paths(upstream_paths: Dict[str, dict]) -> Dict[str, dict]:
    """Drop the routes that are not part of the public API, keep the rest in order."""
    return {
        path: operations
        for path, operations in upstream_paths.items()
        if not path_is_withheld(path)
    }


def path_is_withheld(path: str) -> bool:
    """True for paths excluded from the public spec.

    Excluded: internal routes, moderation and impersonation routes, the
    session-token route, and the image-studio job-status update route.
    """
    if path == "/v1/session_token" or path.startswith("/v1/session_token/"):
        return True
    if path == "/v1/image_studio/update_job_status":
        return True
    if path == "/v1/internal" or path.startswith("/v1/internal/"):
        return True
    if path == "/moderation" or path.startswith("/moderation/"):
        return True
    if path == "/v1/moderation" or path.startswith("/v1/moderation/"):
        return True
    if "impersonat" in path.lower():
        return True
    return False


def cloudflare_response() -> dict:
    """The non-JSON 403 Cloudflare returns before the API key is checked."""
    return {
        "description": f"{CLOUDFLARE_1010} {MISSING_USER_AGENT}",
        "content": {
            "text/html": {
                "schema": {"type": "string"},
            },
        },
    }


def annotate_operations(spec: dict) -> None:
    """Attach the shared 403 to every operation and fix two export artifacts.

    GET operations carry no request body: browsers cannot send one, and the
    handlers read path and query extractors only. Parameters with no schema
    or content are typed as strings, the URL-template names they stand for.
    """
    for operations in spec["paths"].values():
        for method, operation in operations.items():
            if method not in HTTP_METHODS or not isinstance(operation, dict):
                continue
            attach_cloudflare(operation)
            if method == "get":
                operation.pop("requestBody", None)
            _type_untyped_parameters(operation.get("parameters") or [])
        _type_untyped_parameters(operations.get("parameters") or [])


def _type_untyped_parameters(parameters: List[dict]) -> None:
    """Give a parameter with no schema or content the string type of its URL name."""
    for parameter in parameters:
        if "schema" not in parameter and "content" not in parameter and "$ref" not in parameter:
            parameter["schema"] = {"type": "string"}


def attach_cloudflare(operation: dict) -> None:
    """Reference the shared 403 on one operation and keep status codes ordered."""
    responses = dict(operation.get("responses") or {})
    responses["403"] = {"$ref": f"#/components/responses/{CLOUDFLARE_RESPONSE}"}
    operation["responses"] = ordered_responses(responses)


def ordered_responses(responses: dict) -> dict:
    """Sort response codes numerically so 403 sits with the other statuses."""
    def sort_key(code: str):
        """Order numeric status codes before named response keys."""
        return (0, int(code)) if code.isdigit() else (1, code)

    return {code: responses[code] for code in sorted(responses, key=sort_key)}


def normalize_path_parameters(spec: dict) -> None:
    """Match every path parameter to a ``{name}`` in its URL template.

    utoipa publishes the request body as a path parameter named ``request``
    and the path struct as a parameter named ``path``. OpenAPI 3.1 requires
    each path parameter's name to be a template expression. A path struct
    becomes one parameter per template name, and a resolved property schema
    is kept. A template name with no schema becomes a required string. A
    request or form labeled as a path parameter is published as
    ``requestBody``, or as query parameters on a read.
    """
    schemas = spec["components"]["schemas"]
    for path, operations in spec["paths"].items():
        template_names = re.findall(r"\{([^{}]+)\}", path)
        path_level = operations.pop("parameters", None) or []
        for method, operation in operations.items():
            if method not in HTTP_METHODS or not isinstance(operation, dict):
                continue
            merged = _merge_path_level(path_level, operation.get("parameters") or [])
            normalized = _normalized_parameters(
                operation,
                method,
                merged,
                template_names,
                schemas,
            )
            if normalized:
                operation["parameters"] = normalized
            else:
                operation.pop("parameters", None)


def _merge_path_level(path_level: List[dict], op_params: List[dict]) -> List[dict]:
    """Merge path-item parameters into an operation, letting operation entries win."""
    for item in (*path_level, *op_params):
        if isinstance(item, dict) and "$ref" in item:
            raise ValueError(f"unsupported parameter $ref during path-item merge: {item['$ref']}")
    overridden = {
        (item.get("name"), item.get("in"))
        for item in op_params
        if isinstance(item, dict)
    }
    merged = [
        dict(item)
        for item in path_level
        if not isinstance(item, dict) or (item.get("name"), item.get("in")) not in overridden
    ]
    merged.extend(op_params)
    return merged


def _normalized_parameters(operation: dict, method: str, parameters: List[dict],
                           template_names: List[str], schemas: dict) -> List[dict]:
    """Return query parameters plus one path parameter per template name.

    A path parameter that is really a body or a query object is moved
    before it is dropped, so an upload keeps its input.
    """
    others = [parameter for parameter in parameters if parameter.get("in") != "path"]
    exact = {}
    structs = []
    for parameter in parameters:
        if parameter.get("in") != "path":
            continue
        if parameter.get("name") in template_names:
            exact[parameter["name"]] = parameter
        else:
            structs.append(parameter)
    recovered = []
    for parameter in structs:
        expanded = _expand_path_struct(parameter, template_names, schemas)
        if expanded:
            for item in expanded:
                exact.setdefault(item["name"], item)
            continue
        recovered.extend(_rehome_mislabeled_input(operation, method, parameter, schemas))
    path_parameters = []
    for name in template_names:
        parameter = exact.get(name) or _string_path_parameter(name)
        parameter["in"] = "path"
        parameter["name"] = name
        parameter["required"] = True
        path_parameters.append(parameter)
    return others + recovered + path_parameters


def _rehome_mislabeled_input(operation: dict, method: str, parameter: dict, schemas: dict) -> List[dict]:
    """Keep an input utoipa published as a path parameter.

    Reads become query parameters. Writes become ``requestBody`` when
    the operation does not already have one. The upstream schema is kept.
    """
    if method in ("get", "head"):
        return _query_parameters_from_object(parameter, schemas)
    if operation.get("requestBody"):
        return []
    schema = parameter.get("schema")
    if not isinstance(schema, dict):
        return []
    body = {
        "required": bool(parameter.get("required", True)),
        "content": {_request_content_type(parameter, schema): {"schema": schema}},
    }
    if parameter.get("description"):
        body["description"] = parameter["description"]
    operation["requestBody"] = body
    return []


def _query_parameters_from_object(parameter: dict, schemas: dict) -> List[dict]:
    """Explode an object schema into query parameters."""
    obj = _path_object_schema(parameter.get("schema"), schemas)
    if not obj:
        return []
    required = set(obj.get("required") or [])
    queries = []
    for name, prop in (obj.get("properties") or {}).items():
        schema = prop if isinstance(prop, dict) else {"type": "string"}
        item = {
            "name": name,
            "in": "query",
            "required": name in required,
            "schema": schema,
        }
        description = schema.get("description") if isinstance(schema, dict) else None
        if description:
            item["description"] = description
        queries.append(item)
    return queries


def _request_content_type(parameter: dict, schema: dict) -> str:
    """Pick multipart for a form upload and JSON for every other body."""
    ref = schema.get("$ref") if isinstance(schema.get("$ref"), str) else ""
    text = " ".join((parameter.get("description") or "", schema.get("description") or "")).lower()
    name = schema_name(ref) or ""
    if re.search(r"\b(multipart|form)\b", text) or re.search(r"multipart|form$", name, re.IGNORECASE):
        return "multipart/form-data"
    return "application/json"


def _expand_path_struct(parameter: dict, template_names: List[str], schemas: dict) -> List[dict]:
    """Turn a utoipa path struct into template parameters, or return nothing.

    A parameter whose schema is not a path object is a body or query
    mislabeled as a path parameter. The caller keeps that input.
    """
    obj = _path_object_schema(parameter.get("schema"), schemas)
    if obj is None:
        if parameter.get("name") == "path" and len(template_names) == 1:
            return [_string_path_parameter(template_names[0])]
        return []
    properties = obj.get("properties") or {}
    matched = [name for name in template_names if name in properties]
    if not matched:
        return []
    expanded = []
    for name in matched:
        prop = properties[name]
        schema = prop if isinstance(prop, dict) else {"type": "string"}
        description = schema.get("description") or obj.get("description") or f"Path parameter `{name}`."
        expanded.append({
            "name": name,
            "in": "path",
            "required": True,
            "schema": schema,
            "description": description,
        })
    return expanded


def _path_object_schema(schema, schemas: dict) -> Optional[dict]:
    """Return the object schema a path parameter points at, when it resolves."""
    if not isinstance(schema, dict):
        return None
    if "$ref" not in schema:
        if schema.get("type") == "object":
            return schema
        return None
    ref = schema.get("$ref")
    name = schema_name(ref) if isinstance(ref, str) else None
    target = schemas.get(name) if name else None
    if isinstance(target, dict) and target.get("type") == "object":
        return target
    return None


def _string_path_parameter(name: str) -> dict:
    """A required string path parameter for a template name with no schema."""
    return {
        "name": name,
        "in": "path",
        "required": True,
        "schema": {"type": "string"},
        "description": f"Path parameter `{name}`.",
    }


def normalize_multipart_binary_fields(spec: dict) -> None:
    """Publish multipart binary byte-array fields as single binary strings.

    utoipa emits Rust byte buffers in multipart forms as ``type: array`` with
    ``items: {type: integer, format: binary}``. Under OpenAPI 3.1 multipart
    encoding an array sends one part per element, so each such field must be
    a single ``type: string, format: binary`` schema instead.
    """
    schemas = spec["components"]["schemas"]
    visited: Set[str] = set()
    for root in _multipart_request_schemas(spec):
        _normalize_binary_arrays(root, schemas, visited)


def _multipart_request_schemas(spec: dict) -> Iterable[dict]:
    """Yield every schema attached to a ``multipart/form-data`` requestBody."""
    for operations in spec["paths"].values():
        for method, operation in operations.items():
            if method not in HTTP_METHODS or not isinstance(operation, dict):
                continue
            content = (operation.get("requestBody") or {}).get("content") or {}
            multipart = content.get("multipart/form-data")
            if isinstance(multipart, dict) and isinstance(multipart.get("schema"), dict):
                yield multipart["schema"]


def _normalize_binary_arrays(node, schemas: dict, visited: Set[str]) -> None:
    """Recursively rewrite binary integer arrays in a multipart schema tree."""
    if isinstance(node, list):
        for item in node:
            _normalize_binary_arrays(item, schemas, visited)
        return
    if not isinstance(node, dict):
        return
    ref = node.get("$ref")
    if isinstance(ref, str):
        name = schema_name(ref)
        if name and name not in visited and name in schemas:
            visited.add(name)
            _normalize_binary_arrays(schemas[name], schemas, visited)
    if _is_binary_integer_array(node):
        _rewrite_as_binary_string(node)
        return
    for value in node.values():
        _normalize_binary_arrays(value, schemas, visited)


def _is_binary_integer_array(node: dict) -> bool:
    """True when ``node`` is an array of ``{type: integer, format: binary}``."""
    node_type = node.get("type")
    is_array = node_type == "array" or (
        isinstance(node_type, list) and "array" in node_type
    )
    if not is_array:
        return False
    items = node.get("items")
    return (
        isinstance(items, dict)
        and items.get("type") == "integer"
        and items.get("format") == "binary"
    )


def _rewrite_as_binary_string(node: dict) -> None:
    """Replace an integer-array binary schema in place with a binary string."""
    node_type = node.get("type")
    if isinstance(node_type, list):
        new_type = []
        for entry in node_type:
            mapped = "string" if entry == "array" else entry
            if mapped not in new_type:
                new_type.append(mapped)
    else:
        new_type = "string"
    extras = {
        key: value
        for key, value in node.items()
        if key not in ("type", "format", "items")
    }
    node.clear()
    node["type"] = new_type
    node["format"] = "binary"
    node.update(extras)


def _has_binary_integer_array(node, schemas: dict, visited: Set[str]) -> bool:
    """True if any reachable node in a multipart schema is a binary integer array."""
    if isinstance(node, list):
        return any(_has_binary_integer_array(item, schemas, visited) for item in node)
    if not isinstance(node, dict):
        return False
    ref = node.get("$ref")
    if isinstance(ref, str):
        name = schema_name(ref)
        if name and name not in visited and name in schemas:
            visited.add(name)
            if _has_binary_integer_array(schemas[name], schemas, visited):
                return True
    if _is_binary_integer_array(node):
        return True
    return any(_has_binary_integer_array(value, schemas, visited) for value in node.values())


def prune_schemas(spec: dict) -> None:
    """Keep schemas reachable from the public paths and the shared 403."""
    schemas = spec["components"]["schemas"]
    pending = _refs_under(spec["paths"]) | _refs_under(spec["components"]["responses"])
    keep: Set[str] = set()
    while pending:
        ref = pending.pop()
        name = schema_name(ref)
        if name is None or name in keep:
            continue
        if name not in schemas:
            raise ValueError(f"unresolved schema ref {ref}")
        keep.add(name)
        pending |= _refs_under(schemas[name])
    spec["components"]["schemas"] = {
        name: schema for name, schema in schemas.items() if name in keep
    }


def _refs_under(node) -> Set[str]:
    """Collect every ``$ref`` string under a JSON value."""
    found: Set[str] = set()
    if isinstance(node, dict):
        ref = node.get("$ref")
        if isinstance(ref, str):
            found.add(ref)
        for value in node.values():
            found |= _refs_under(value)
    elif isinstance(node, list):
        for item in node:
            found |= _refs_under(item)
    return found


def schema_name(ref: str) -> Optional[str]:
    """Return the schema name for a components schema ref.

    Non-schema refs are ignored by the pruner.
    """
    prefix = "#/components/schemas/"
    if not ref.startswith(prefix):
        return None
    return ref[len(prefix):].replace("~1", "/").replace("~0", "~")


def assert_public_invariants(spec: dict) -> None:
    """Fail generation when the public spec has a withheld path or a personal address."""
    for path in spec["paths"]:
        if path_is_withheld(path):
            raise ValueError(f"withheld path remained: {path}")
    _assert_refs_resolve(spec)
    for path, operations in spec["paths"].items():
        if isinstance(operations.get("get"), dict) and "requestBody" in operations["get"]:
            raise ValueError(f"GET {path} still declares a request body")
    rendered = json.dumps(spec)
    if "impersonat" in rendered.lower():
        raise ValueError("public spec still mentions impersonation")
    if EMAIL_PATTERN.search(rendered):
        raise ValueError("public spec still contains an email address")
    contact = spec["info"].get("contact") or {}
    if "email" in contact:
        raise ValueError("public spec contact still has an email")
    for path, operations in spec["paths"].items():
        template_names = re.findall(r"\{([^{}]+)\}", path)
        for method, operation in operations.items():
            if method not in HTTP_METHODS or not isinstance(operation, dict):
                continue
            names = [
                parameter.get("name")
                for parameter in operation.get("parameters") or []
                if parameter.get("in") == "path"
            ]
            if names != template_names:
                raise ValueError(f"{method.upper()} {path} path parameters {names} != {template_names}")
            for parameter in operation.get("parameters") or []:
                if parameter.get("in") == "path" and parameter.get("required") is not True:
                    raise ValueError(f"{path} path parameter {parameter.get('name')} is not required")
    visited: Set[str] = set()
    for root in _multipart_request_schemas(spec):
        if _has_binary_integer_array(root, spec["components"]["schemas"], visited):
            raise ValueError("multipart schema still declares a binary integer array")


def _assert_refs_resolve(spec: dict) -> None:
    """Every internal $ref must name a component that is still in the document."""
    def visit(node):
        """Walk one JSON node and check each $ref it holds."""
        if isinstance(node, dict):
            for key, value in node.items():
                if key == "$ref":
                    if not _ref_resolves(spec, value):
                        raise ValueError(f"dangling $ref: {value}")
                else:
                    visit(value)
        elif isinstance(node, list):
            for item in node:
                visit(item)
    visit(spec)


def _ref_resolves(spec: dict, ref: str) -> bool:
    """True when a local JSON pointer ``#/...`` names an existing node."""
    if not ref.startswith("#/"):
        return False
    node = spec
    for part in ref[2:].split("/"):
        part = part.replace("~1", "/").replace("~0", "~")
        if not isinstance(node, dict) or part not in node:
            return False
        node = node[part]
    return True


def _check_committed() -> int:
    """Re-run the overlay on the committed file and compare the output with it."""
    if not PUBLIC_PATH.is_file():
        print(f"missing {PUBLIC_PATH.relative_to(REPO_ROOT)}", file=sys.stderr)
        return 1
    committed = PUBLIC_PATH.read_text(encoding="utf-8")
    spec = json.loads(committed)
    if spec.get("x-artcraft-generator") is None:
        print("frontend/api.json has no generator marker", file=sys.stderr)
        return 1
    assert_public_invariants(spec)
    rendered = _render(build_public_spec(spec))
    if committed != rendered:
        print(
            "frontend/api.json is not stable under the overlay. Regenerate it from the export.",
            file=sys.stderr,
        )
        return 1
    print("frontend/api.json passes the public invariants and the overlay is stable")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
