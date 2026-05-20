# zod-arrow

A Zod-like validation library using Rust + NAPI with **Apache Arrow** for high-performance dynamic schema validation and data serialization.

## Features

- **Zod-compatible API** — fluent builders: `z.object({ name: z.string().email() })`
- **19 builtin validators** — email, url, uuid (v4/v7), ip (v4/v6), date, datetime, time, creditCard, phone, hexColor, emoji, base64, cuid, cuid2, nanoid, startsWith, endsWith, includes
- **Number constraints** — min, max, positive, negative, multipleOf, finite, safe, int
- **String/Array constraints** — min/max/length, nonempty, regex
- **Object utilities** — pick, omit, partial, required, extend
- **Default & catch values**
- **Apache Arrow IPC** — encode validated data to Arrow format, decode Arrow back to JSON
- **Schema serialization** — round-trip schemas through Arrow IPC buffers (stores Zod schema in Arrow metadata)
- **Codegen** — TypeScript type generation and JSON Schema export
- **58 tests** — all passing, `cargo clippy -- -D warnings` clean
- **2.2x faster** than Zod for simple invalid, **1.3x faster** for complex invalid

## Prerequisites

- Node.js >= 18.0.0
- Bun >= 1.0.0
- Rust toolchain (stable)

## Installation

```bash
bun install
```

## Building

### Release build
```bash
bun run build
```

### Debug build
```bash
bun run build:debug
```

## Testing

```bash
bun test
```

## Usage

```ts
import { z } from 'zod-arrow'

// Define a schema
const User = z.object({
  name: z.string().min(2).nonempty(),
  email: z.string().email(),
  age: z.number().positive().int(),
  tags: z.array(z.string()).optional(),
})

// Validate
const result = User.safeParse({ name: 'Alice', email: 'alice@example.com', age: 30 })
// → { success: true, data: { name: 'Alice', email: 'alice@example.com', age: 30 } }

// Parse (throws on invalid)
const data = User.parse({ name: 'Bob', email: 'bob@example.com', age: 25 })

// Encode to Apache Arrow IPC
const buf = z.encodeToArrow(JSON.stringify([data]), User.toJSON())

// Decode back to JSON
const decoded = z.decodeFromArrow(buf)

// Export Arrow schema for interop
const arrowSchema = z.getArrowSchema(User.toJSON())

// Object utilities
const PartialUser = User.partial()
const NameOnly = User.pick(['name'])
const WithRole = User.extend({ role: z.string() })

// Codegen: TypeScript types
const tsTypes = z.generateTypes(User.toJSON(), 'User')
// → export interface User { name: string; email: string; age: number; tags?: string[] }

// Codegen: JSON Schema
const jsonSchema = z.toJsonSchema(User.toJSON())
```

## Supported Types

`z.string()`, `z.number()`, `z.integer()`, `z.boolean()`, `z.null()`, `z.optional()`, `z.nullable()`, `z.array()`, `z.object()`, `z.enum()`, `z.union()`, `z.literal()`, `z.any()`, `z.unknown()`

## Schema Serialization

Schemas are stored as JSON strings. Use `toJSON()` to export and recreate:

```ts
const schema = z.object({ name: z.string() })
const json = schema.toJSON()
const restored = new ZodSchemaInstance(json)
restored.parse({ name: 'test' })
```

Arrow IPC buffers preserve the full Zod schema in metadata (`zod:schema` key):

```ts
const buf = toBuffer(schema.toJSON())
const restored = JSON.parse(fromBuffer(buf))
```

## Benchmarks

```bash
bun run bench
```

Results (vs Zod):
- Simple invalid: **2.2x faster**
- Complex invalid: **1.3x faster**

## Project Structure

- `Cargo.toml` — Rust crate with `napi`, `arrow` (v54), `serde_json`
- `src/schema.rs` — Core ZodSchema struct with all type definitions
- `src/parser.rs` — Recursive JSON validator with constraint/validator checks
- `src/validators.rs` — 19 builtin string validators (manual parsing, no regex)
- `src/arrow_serde.rs` — ZodSchema↔Arrow Schema, IPC buffer I/O, JSON↔Arrow encoding
- `src/codegen.rs` — TypeScript type generation and JSON Schema export
- `src/lib.rs` — NAPI bindings
- `src/index.ts` — TypeScript wrapper with fluent API

## Code Quality

```bash
bun run lint      # cargo clippy -- -D warnings
bun run type-check # tsc --noEmit
bun run format    # rustfmt
```

## License

MIT
