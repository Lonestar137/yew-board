
```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
npm install -D tailwindcss@latest postcss@latest autoprefixer@latest
npx @tailwindcss/cli -i ./src/input.css -o ./src/static/output.css --watch
trunk serve --open

```
