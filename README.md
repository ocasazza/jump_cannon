# Jump Cannon


### Development
First install trunk:
```bash
# Install trunk for WASM development
cargo install trunk
```

Then serve the web app:
```bash
# Start the development server
trunk serve

# Or build for production
trunk build --release
```

## Data Format

The tool supports JSON graphs with flexible metadata:

```json
{
  "nodes": [
    {"id": "n0_0", "meta": {"row": 0, "col": 0, "traffic": 0.1}}
  ],
  "edges": [
    {"source": "n0_0", "target": "n0_1", "meta": {"capacity": 1.0}}
  ]
}
```

See [graph_generation_language](https://github.com/ocasazza/graph_generation_language) for more fun.

## Refs
- http://s2geometry.io/
- https://github.com/BurntSushi/fst
- https://rocksdb.org/
- https://typesense.org/
- https://duckdb.org/
