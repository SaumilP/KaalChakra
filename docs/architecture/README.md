# Architecture diagrams

The README shows these as Mermaid (GitHub renders them). The `.puml` files are the same views in C4-PlantUML for editing
and export to SVG or PNG:

```sh
plantuml -tsvg docs/architecture/*.puml        # needs Java and PlantUML; C4 includes are fetched from GitHub
```

Or paste a file into <https://www.plantuml.com/plantuml> or use the VS Code PlantUML extension.

- `c4-context.puml`: system context
- `c4-container.puml`: containers
- `c4-component.puml`: engine components
