import { describe, it, expect } from 'bun:test'
import { z, fromBuffer, toBuffer } from '../src/index'

// ── String ──────────────────────────────────────────

describe('ZodString', () => {
  it('validates strings', () => {
    expect(z.string().safeParse('hello').success).toBe(true)
    expect(z.string().safeParse(42).success).toBe(false)
  })
  it('enforces min/max length', () => {
    expect(z.string().min(3).safeParse('ab').success).toBe(false)
    expect(z.string().min(3).safeParse('abc').success).toBe(true)
    expect(z.string().max(5).safeParse('hello!').success).toBe(false)
    expect(z.string().max(5).safeParse('hello').success).toBe(true)
  })
  it('enforces exact length', () => {
    const s = z.string().length(5)
    expect(s.safeParse('hello').success).toBe(true)
    expect(s.safeParse('hi').success).toBe(false)
    expect(s.safeParse('hello!').success).toBe(false)
  })
  it('enforces nonempty', () => {
    expect(z.string().nonempty().safeParse('').success).toBe(false)
    expect(z.string().nonempty().safeParse('x').success).toBe(true)
  })
  it('enforces regex', () => {
    const s = z.string().regex('^\\d{3}-\\d{4}$')
    expect(s.safeParse('123-4567').success).toBe(true)
    expect(s.safeParse('12-345').success).toBe(false)
  })
  it('validates email', () => {
    expect(z.string().email().safeParse('a@b.co').success).toBe(true)
    expect(z.string().email().safeParse('user+tag@example.com').success).toBe(true)
    expect(z.string().email().safeParse('not-email').success).toBe(false)
    expect(z.string().email().safeParse('').success).toBe(false)
  })
  it('validates url', () => {
    expect(z.string().url().safeParse('http://example.com').success).toBe(true)
    expect(z.string().url().safeParse('https://example.com/path').success).toBe(true)
    expect(z.string().url().safeParse('not-url').success).toBe(false)
  })
  it('validates uuid', () => {
    expect(z.string().uuid().safeParse('550e8400-e29b-41d4-a716-446655440000').success).toBe(true)
    expect(z.string().uuid().safeParse('not-uuid').success).toBe(false)
  })
  it('validates uuidv4', () => {
    expect(z.string().uuidv4().safeParse('550e8400-e29b-41d4-a716-446655440000').success).toBe(true)
    expect(z.string().uuidv4().safeParse('550e8400-e29b-71d4-a716-446655440000').success).toBe(false)
  })
  it('validates date (ISO)', () => {
    expect(z.string().date().safeParse('2024-01-15').success).toBe(true)
    expect(z.string().date().safeParse('2024-02-29').success).toBe(true)  // leap year
    expect(z.string().date().safeParse('2023-02-29').success).toBe(false) // not leap
    expect(z.string().date().safeParse('2024-13-01').success).toBe(false) // bad month
    expect(z.string().date().safeParse('not-date').success).toBe(false)
  })
  it('validates datetime (ISO)', () => {
    expect(z.string().datetime().safeParse('2024-01-15T14:30:00Z').success).toBe(true)
    expect(z.string().datetime().safeParse('2024-01-15T14:30:00+05:30').success).toBe(true)
    expect(z.string().datetime().safeParse('2024-01-15').success).toBe(false)
  })
  it('validates time', () => {
    expect(z.string().time().safeParse('14:30:00').success).toBe(true)
    expect(z.string().time().safeParse('25:00:00').success).toBe(false)
  })
  it('validates ipv4', () => {
    expect(z.string().ipv4().safeParse('192.168.1.1').success).toBe(true)
    expect(z.string().ipv4().safeParse('256.0.0.1').success).toBe(false)
  })
  it('validates ipv6', () => {
    expect(z.string().ipv6().safeParse('::1').success).toBe(true)
    expect(z.string().ipv6().safeParse('2001:db8::1').success).toBe(true)
    expect(z.string().ipv6().safeParse('fe80::1').success).toBe(true)
    expect(z.string().ipv6().safeParse('not-ip').success).toBe(false)
  })
  it('validates ip (v4 or v6)', () => {
    expect(z.string().ip().safeParse('192.168.1.1').success).toBe(true)
    expect(z.string().ip().safeParse('::1').success).toBe(true)
    expect(z.string().ip().safeParse('not-ip').success).toBe(false)
  })
  it('validates credit card (Luhn)', () => {
    expect(z.string().creditCard().safeParse('4111111111111111').success).toBe(true)  // Visa
    expect(z.string().creditCard().safeParse('5500000000000004').success).toBe(true)  // MC
    expect(z.string().creditCard().safeParse('1234').success).toBe(false)
  })
  it('validates phone (E.164)', () => {
    expect(z.string().phone().safeParse('+14155552671').success).toBe(true)
    expect(z.string().phone().safeParse('555-1234').success).toBe(false)
  })
  it('validates hex color', () => {
    expect(z.string().hexColor().safeParse('#ff6600').success).toBe(true)
    expect(z.string().hexColor().safeParse('#fff').success).toBe(true)
    expect(z.string().hexColor().safeParse('#xyz').success).toBe(false)
  })
  it('validates base64', () => {
    expect(z.string().base64().safeParse('SGVsbG8=').success).toBe(true)
    expect(z.string().base64().safeParse('!!!').success).toBe(false)
  })
  it('validates emoji presence', () => {
    expect(z.string().emoji().safeParse('hello 😀').success).toBe(true)
    expect(z.string().emoji().safeParse('plain').success).toBe(false)
  })
  it('validates cuid', () => {
    expect(z.string().cuid().safeParse('ck9m8v3y10001jo1k4a2zb5h6').success).toBe(true)
    expect(z.string().cuid().safeParse('x').success).toBe(false)
  })
  it('validates cuid2', () => {
    expect(z.string().cuid2().safeParse('abcdefghijklmnopqrst').success).toBe(true)
    expect(z.string().cuid2().safeParse('SHOUT').success).toBe(false)
  })
  it('validates nanoid', () => {
    expect(z.string().nanoid().safeParse('abcdefghij').success).toBe(true)
    expect(z.string().nanoid().safeParse('ab').success).toBe(false)
  })
  it('validates startsWith/endsWith/includes', () => {
    expect(z.string().startsWith('hi').safeParse('hi there').success).toBe(true)
    expect(z.string().startsWith('hi').safeParse('hello').success).toBe(false)
    expect(z.string().endsWith('bye').safeParse('good bye').success).toBe(true)
    expect(z.string().endsWith('bye').safeParse('hello').success).toBe(false)
    expect(z.string().includes('test').safeParse('this test').success).toBe(true)
    expect(z.string().includes('test').safeParse('no match').success).toBe(false)
  })
})

// ── Number ──────────────────────────────────────────

describe('ZodNumber', () => {
  it('validates numbers', () => {
    expect(z.number().safeParse(42).success).toBe(true)
    expect(z.number().safeParse(3.14).success).toBe(true)
    expect(z.number().safeParse('42').success).toBe(false)
  })
  it('enforces min/max', () => {
    const n = z.number().min(0).max(100)
    expect(n.safeParse(-1).success).toBe(false)
    expect(n.safeParse(101).success).toBe(false)
    expect(n.safeParse(50).success).toBe(true)
  })
  it('enforces positive/negative', () => {
    expect(z.number().positive().safeParse(1).success).toBe(true)
    expect(z.number().positive().safeParse(0).success).toBe(false)
    expect(z.number().positive().safeParse(-1).success).toBe(false)
    expect(z.number().negative().safeParse(-1).success).toBe(true)
    expect(z.number().negative().safeParse(0).success).toBe(false)
    expect(z.number().negative().safeParse(1).success).toBe(false)
  })
  it('enforces nonnegative/nonpositive', () => {
    expect(z.number().nonnegative().safeParse(0).success).toBe(true)
    expect(z.number().nonnegative().safeParse(-1).success).toBe(false)
    expect(z.number().nonpositive().safeParse(0).success).toBe(true)
    expect(z.number().nonpositive().safeParse(1).success).toBe(false)
  })
  it('enforces multipleOf', () => {
    expect(z.number().multipleOf(5).safeParse(10).success).toBe(true)
    expect(z.number().multipleOf(5).safeParse(7).success).toBe(false)
  })
  it('enforces finite', () => {
    expect(z.number().finite().safeParse(1).success).toBe(true)
  })
  it('enforces safe integer', () => {
    expect(z.number().safe().safeParse(42).success).toBe(true)
  })
})

// ── Integer ─────────────────────────────────────────

describe('ZodInteger', () => {
  it('validates integers', () => {
    expect(z.integer().safeParse(42).success).toBe(true)
    expect(z.integer().safeParse(3.14).success).toBe(false)
    expect(z.integer().safeParse(-10).success).toBe(true)
  })
  it('supports number().int()', () => {
    expect(z.number().int().safeParse(42).success).toBe(true)
    expect(z.number().int().safeParse(3.14).success).toBe(false)
  })
})

// ── Boolean ─────────────────────────────────────────

describe('ZodBoolean', () => {
  it('validates booleans', () => {
    expect(z.boolean().safeParse(true).success).toBe(true)
    expect(z.boolean().safeParse(false).success).toBe(true)
    expect(z.boolean().safeParse(1).success).toBe(false)
    expect(z.boolean().safeParse('true').success).toBe(false)
  })
})

// ── Array ───────────────────────────────────────────

describe('ZodArray', () => {
  it('validates arrays', () => {
    expect(z.array(z.number()).safeParse([1, 2, 3]).success).toBe(true)
    expect(z.array(z.number()).safeParse([1, 'two', 3]).success).toBe(false)
    expect(z.array(z.number()).safeParse('not-array').success).toBe(false)
  })
  it('enforces nonempty', () => {
    expect(z.array(z.string()).nonempty().safeParse([]).success).toBe(false)
    expect(z.array(z.string()).nonempty().safeParse(['a']).success).toBe(true)
  })
  it('enforces min/max length', () => {
    const a = z.array(z.number()).min(2).max(4)
    expect(a.safeParse([1]).success).toBe(false)
    expect(a.safeParse([1, 2, 3, 4, 5]).success).toBe(false)
    expect(a.safeParse([1, 2, 3]).success).toBe(true)
  })
})

// ── Object ──────────────────────────────────────────

describe('ZodObject', () => {
  it('validates objects', () => {
    const obj = z.object({ name: z.string(), age: z.number() })
    expect(obj.safeParse({ name: 'Alice', age: 30 }).success).toBe(true)
    expect(obj.safeParse({ name: 'Alice' }).success).toBe(false)
    expect(obj.safeParse({ name: 'Alice', age: 'thirty' }).success).toBe(false)
  })
  it('pick - selects keys', () => {
    const obj = z.object({ name: z.string(), age: z.number(), email: z.string() })
    const picked = obj.pick(['name', 'email'])
    expect(picked.safeParse({ name: 'Alice', email: 'a@b.com' }).success).toBe(true)
    expect(picked.safeParse({ name: 'Alice', age: 30 }).success).toBe(false)
  })
  it('omit - removes keys', () => {
    const obj = z.object({ name: z.string(), age: z.number(), email: z.string() })
    const omitted = obj.omit(['email'])
    expect(omitted.safeParse({ name: 'Alice', age: 30 }).success).toBe(true)
    expect(omitted.safeParse({ name: 'Alice', email: 'a@b.com' }).success).toBe(false)
  })
  it('partial - makes all fields optional', () => {
    const obj = z.object({ name: z.string(), age: z.number() })
    expect(obj.partial().safeParse({}).success).toBe(true)
    expect(obj.partial().safeParse({ name: 'Alice' }).success).toBe(true)
  })
  it('required - makes all fields required', () => {
    const obj = z.object({ name: z.string(), age: z.optional(z.number()) })
    expect(obj.safeParse({ name: 'Alice' }).success).toBe(true)
    expect(obj.required().safeParse({ name: 'Alice' }).success).toBe(false)
    expect(obj.required().safeParse({ name: 'Alice', age: 30 }).success).toBe(true)
  })
  it('extend - adds fields', () => {
    const base = z.object({ name: z.string() })
    const ext = base.extend({ age: z.number() })
    expect(ext.safeParse({ name: 'Alice', age: 30 }).success).toBe(true)
    expect(ext.safeParse({ name: 'Alice' }).success).toBe(false)
  })
})

// ── Enum ────────────────────────────────────────────

describe('ZodEnum', () => {
  it('validates enum values', () => {
    expect(z.enum(['a', 'b', 'c']).safeParse('a').success).toBe(true)
    expect(z.enum(['a', 'b', 'c']).safeParse('d').success).toBe(false)
  })
})

// ── Optional & Nullable ─────────────────────────────

describe('ZodOptional & ZodNullable', () => {
  it('handles optional fields', () => {
    const obj = z.object({ name: z.string(), age: z.optional(z.number()) })
    expect(obj.safeParse({ name: 'Alice' }).success).toBe(true)
    expect(obj.safeParse({ name: 'Alice', age: 30 }).success).toBe(true)
  })
  it('handles nullable fields', () => {
    const obj = z.object({ name: z.string(), nickname: z.nullable(z.string()) })
    expect(obj.safeParse({ name: 'Alice', nickname: null }).success).toBe(true)
    expect(obj.safeParse({ name: 'Alice', nickname: 'Ali' }).success).toBe(true)
  })
  it('.optional() on string/number works', () => {
    const obj = z.object({ name: z.string().optional() })
    expect(obj.safeParse({}).success).toBe(true)
  })
  it('.nullable() on string/number works', () => {
    const obj = z.object({ name: z.string().nullable() })
    expect(obj.safeParse({ name: null }).success).toBe(true)
  })
})

// ── Literal ─────────────────────────────────────────

describe('ZodLiteral', () => {
  it('validates literals', () => {
    expect(z.literal('hello').safeParse('hello').success).toBe(true)
    expect(z.literal('hello').safeParse('world').success).toBe(false)
    expect(z.literal(42).safeParse(42).success).toBe(true)
    expect(z.literal(42).safeParse(43).success).toBe(false)
    expect(z.literal(true).safeParse(true).success).toBe(true)
  })
})

// ── Union ───────────────────────────────────────────

describe('ZodUnion', () => {
  it('matches any union variant', () => {
    expect(z.union(z.string(), z.number()).safeParse('hello').success).toBe(true)
    expect(z.union(z.string(), z.number()).safeParse(42).success).toBe(true)
    expect(z.union(z.string(), z.number()).safeParse(true).success).toBe(false)
  })
})

// ── Default & Catch ─────────────────────────────────

describe('Default & Catch', () => {
  it('default replaces null', () => {
    const obj = z.object({
      name: z.string(),
      age: z.number().default(0),
    })
    // Default replaces null before validation → age becomes 0
    expect(obj.safeParse({ name: 'Alice', age: null }).success).toBe(true)
  })
})

// ── Arrow Buffer ────────────────────────────────────

describe('Arrow Buffer Serialization', () => {
  it('round-trips schema through Arrow IPC buffer', () => {
    const schema = z.object({ name: z.string(), age: z.number() })
    const buf = toBuffer(schema.toJSON())
    expect(buf.length).toBeGreaterThan(0)
    const restored = JSON.parse(fromBuffer(buf))
    expect(restored.type_def).toBeDefined()
  })
  it('preserves builtin validators through buffer', () => {
    const schema = z.object({ email: z.string().email() })
    const buf = toBuffer(schema.toJSON())
    const restored = JSON.parse(fromBuffer(buf))
    expect(restored.type_def.Object[0][1].builtin_validator).toBeDefined()
  })
})

describe('Arrow Data Encoding', () => {
  it('encodes JSON to Arrow IPC and decodes back', () => {
    const schema = z.object({ name: z.string(), age: z.number(), active: z.boolean() })
    const data = [{ name: 'Alice', age: 30, active: true }]
    const buf = z.encodeToArrow(JSON.stringify(data), schema.toJSON())
    expect(buf.length).toBeGreaterThan(0)
    const decoded = JSON.parse(z.decodeFromArrow(buf))
    expect(decoded.length).toBe(1)
    expect(decoded[0].name).toBe('Alice')
    expect(decoded[0].age).toBe(30.0)
    expect(decoded[0].active).toBe(true)
  })
  it('encodes nested data (arrays)', () => {
    const schema = z.object({ tags: z.array(z.string()) })
    const data = [{ tags: ['a', 'b', 'c'] }]
    const buf = z.encodeToArrow(JSON.stringify(data), schema.toJSON())
    const decoded = JSON.parse(z.decodeFromArrow(buf))
    expect(decoded[0].tags).toEqual(['a', 'b', 'c'])
  })
  it('exports Arrow schema as JSON', () => {
    const schema = z.object({ name: z.string(), age: z.number() })
    const arrowSchema = JSON.parse(z.getArrowSchema(schema.toJSON()))
    expect(arrowSchema.fields).toBeDefined()
    expect(arrowSchema.fields.length).toBe(2)
    expect(arrowSchema.fields[0].name).toBe('name')
    expect(arrowSchema.fields[0].type).toContain('Utf8')
  })
})

// ── Code Generation ─────────────────────────────────

describe('Code Generation', () => {
  it('generates TypeScript types', () => {
    const schema = z.object({ name: z.string(), age: z.number() })
    const types = z.generateTypes(schema.toJSON(), 'User')
    expect(types).toContain('interface User')
    expect(types).toContain('name: string')
    expect(types).toContain('age: number')
  })
  it('generates JSON Schema', () => {
    const schema = z.object({ name: z.string() })
    const js = z.toJsonSchema(schema.toJSON())
    expect(js).toContain('"type": "object"')
    expect(js).toContain('"string"')
  })
})
