#!/usr/bin/env python3
"""Make the built site CSP-clean: move every inline <script> out of HTML into a content-hashed file.

trunk injects an inline module loader (with hashed file names) and index.html carries a small service-worker
registration script. With the loader external, `script-src 'self' 'wasm-unsafe-eval'` is enough and the CSP needs
neither 'unsafe-inline' nor per-build hashes in headers.

Usage: python3 scripts/postbuild-csp.py dist      (idempotent; exits non-zero if any inline script remains)
"""
import hashlib, pathlib, re, sys

root = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "dist")
pattern = re.compile(r"<script(?P<attrs>[^>]*)>(?P<body>.*?)</script>", re.S)
moved = 0
for page in root.rglob("*.html"):
    html = page.read_text(encoding="utf-8")

    def externalize(m):
        global moved
        attrs, body = m["attrs"], m["body"]
        if re.search(r"\bsrc\s*=", attrs) or not body.strip():
            return m[0]
        if re.search(r"""type\s*=\s*["'](?!module|text/javascript)""", attrs):
            raise SystemExit(f"{page}: inline script of unsupported type: {attrs.strip()}")
        digest = hashlib.sha256(body.encode()).hexdigest()[:16]
        name = f"boot-{digest}.js"
        (root / name).write_text(body.strip() + "\n", encoding="utf-8")
        moved += 1
        return f'<script{attrs} src="/{name}"></script>'

    new = pattern.sub(externalize, html)
    if new != html:
        page.write_text(new, encoding="utf-8")

left = [p for p in root.rglob("*.html") if any(not re.search(r"\bsrc\s*=", m["attrs"]) and m["body"].strip() for m in pattern.finditer(p.read_text(encoding="utf-8")))]
inline_handlers = [p for p in root.rglob("*.html") if re.search(r"\son[a-z]+\s*=", p.read_text(encoding="utf-8"))]
if left or inline_handlers:
    sys.exit(f"inline scripts or event handlers remain in: {left + inline_handlers}")
print(f"postbuild-csp: externalized {moved} inline script(s)")
