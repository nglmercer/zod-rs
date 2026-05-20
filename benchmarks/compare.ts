import { z as zodArrow } from '../src/index'
import { z as zod } from 'zod'

const ITERATIONS = 50_000
const WARMUP = 5_000

function bench(name: string, fn: () => void) {
  for (let i = 0; i < WARMUP; i++) fn()
  const start = performance.now()
  for (let i = 0; i < ITERATIONS; i++) fn()
  const elapsed = performance.now() - start
  const opsPerSec = Math.round((ITERATIONS / elapsed) * 1000)
  const usPerOp = (elapsed * 1000 / ITERATIONS).toFixed(2)
  console.log(`  ${opsPerSec.toLocaleString().padStart(14)} ops/s  ${usPerOp.padStart(6)} µs/op  — ${name}`)
}

// ── Schemas ──────────────────────────────────────────────

const simpleSchema = zodArrow.object({
  name: zodArrow.string().min(2).max(100),
  age: zodArrow.number().min(0).max(150),
  active: zodArrow.boolean(),
})

const zodSimpleSchema = zod.object({
  name: zod.string().min(2).max(100),
  age: zod.number().min(0).max(150),
  active: zod.boolean(),
})

const complexSchema = zodArrow.object({
  id: zodArrow.number(),
  name: zodArrow.string().min(1).max(200),
  email: zodArrow.string().regex('^[^@]+@[^@]+\\.[^@]+$'),
  role: zodArrow.enum(['admin', 'user', 'guest', 'viewer']),
  tags: zodArrow.array(zodArrow.string()),
  metadata: zodArrow.object({
    created: zodArrow.string(),
    score: zodArrow.number().min(0).max(100),
    flags: zodArrow.array(zodArrow.boolean()),
  }),
})

const zodComplexSchema = zod.object({
  id: zod.number(),
  name: zod.string().min(1).max(200),
  email: zod.string().regex(/^[^@]+@[^@]+\.[^@]+$/),
  role: zod.enum(['admin', 'user', 'guest', 'viewer']),
  tags: zod.array(zod.string()),
  metadata: zod.object({
    created: zod.string(),
    score: zod.number().min(0).max(100),
    flags: zod.array(zod.boolean()),
  }),
})

// ── Data ──────────────────────────────────────────────────

const validSimple = { name: 'Alice', age: 30, active: true }
const invalidSimple = { name: 'A', age: -1, active: 'yes' }

const validComplex = {
  id: 1,
  name: 'Alice Johnson',
  email: 'alice@example.com',
  role: 'admin',
  tags: ['dev', 'ops', 'rust'],
  metadata: {
    created: '2024-01-01',
    score: 85,
    flags: [true, false, true],
  },
}

const invalidComplex = {
  id: 'not-a-number',
  name: '',
  email: 'bad-email',
  role: 'superadmin',
  tags: ['dev', 42, 'rust'],
  metadata: {
    created: 123,
    score: 999,
    flags: [true, 'no', true],
  },
}

// ── Deeply Nested ─────────────────────────────────────────

const deepSchema = zodArrow.object({
  level1: zodArrow.object({
    level2: zodArrow.object({
      value: zodArrow.string(),
      numbers: zodArrow.array(zodArrow.number()),
    }),
  }),
})

const zodDeepSchema = zod.object({
  level1: zod.object({
    level2: zod.object({
      value: zod.string(),
      numbers: zod.array(zod.number()),
    }),
  }),
})

const validDeep = {
  level1: {
    level2: {
      value: 'deep',
      numbers: [1, 2, 3, 4, 5],
    },
  },
}

// ── Arrow Buffer Serialization ───────────────────────────

const buffer = zodArrow.toBuffer(complexSchema.toJSON())

// ── WARMUP ────────────────────────────────────────────────

for (let i = 0; i < WARMUP; i++) {
  simpleSchema.safeParse(validSimple)
  zodSimpleSchema.safeParse(validSimple)
  complexSchema.safeParse(validComplex)
  zodComplexSchema.safeParse(validComplex)
}

// ── RESULTS ───────────────────────────────────────────────

console.log(`\nBenchmark: ${ITERATIONS.toLocaleString()} iterations per test\n`)
console.log('── Simple (3 fields) ───────────────────────────')
bench('zod-arrow simple valid',   () => simpleSchema.safeParse(validSimple))
bench('zod        simple valid',   () => zodSimpleSchema.safeParse(validSimple))
bench('zod-arrow simple invalid', () => simpleSchema.safeParse(invalidSimple))
bench('zod        simple invalid', () => zodSimpleSchema.safeParse(invalidSimple))

console.log('\n── Complex (6 fields + nested) ─────────────────')
bench('zod-arrow complex valid',   () => complexSchema.safeParse(validComplex))
bench('zod        complex valid',   () => zodComplexSchema.safeParse(validComplex))
bench('zod-arrow complex invalid', () => complexSchema.safeParse(invalidComplex))
bench('zod        complex invalid', () => zodComplexSchema.safeParse(invalidComplex))

console.log('\n── Deeply Nested (3 levels) ─────────────────────')
bench('zod-arrow deep valid', () => deepSchema.safeParse(validDeep))
bench('zod        deep valid', () => zodDeepSchema.safeParse(validDeep))

console.log('\n── Arrow Buffer Serialization ───────────────────')
bench('zod-arrow encode to Arrow', () => zodArrow.toBuffer(complexSchema.toJSON()))
bench('zod-arrow decode from Arrow', () => zodArrow.fromBuffer(buffer))
