
```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
npx @tailwindcss/cli -i ./src/input.css -o ./src/static/output.css --watch
trunk serve --open

```
