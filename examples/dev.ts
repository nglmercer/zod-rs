import { z, fromBuffer, toBuffer } from '../src/index'

console.log('=== Zod-Arrow Validation ===\n')

const schema = z.object({
  name: z.string().min(2).max(100),
  age: z.number().min(0).max(150),
  email: z.string().regex('^[^@]+@[^@]+$'),
  role: z.enum(['admin', 'user', 'guest']),
  tags: z.array(z.string()),
  metadata: z.object({
    active: z.boolean(),
    score: z.number().min(0).max(100).optional(),
  }),
})

console.log('Schema defined (JSON):', schema.toJSON())

const validData = {
  name: 'Alice',
  age: 30,
  email: 'alice@example.com',
  role: 'admin',
  tags: ['dev', 'ops'],
  metadata: { active: true, score: 85.5 },
}

const invalidData = {
  name: 'A',
  age: -1,
  email: 'not-an-email',
  role: 'superadmin',
  tags: 'not-array',
  metadata: { active: 'yes' as any },
}

console.log('\n--- Valid Data ---')
const validResult = schema.safeParse(validData)
console.log('Success:', validResult.success)
if (validResult.success) {
  console.log('Data:', validResult.data)
}

console.log('\n--- Invalid Data ---')
const invalidResult = schema.safeParse(invalidData)
console.log('Success:', invalidResult.success)
if (!invalidResult.success && invalidResult.errors) {
  console.log('Errors:')
  for (const err of invalidResult.errors) {
    console.log(`  [${err.errorType}] ${err.message} (path: ${err.path})`)
  }
}

console.log('\n=== Arrow Buffer Serialization ===')

const buf = toBuffer(schema.toJSON())
console.log('Arrow IPC buffer size:', buf.length, 'bytes')

const restoredJson = fromBuffer(buf)
console.log('Restored from Arrow buffer:', restoredJson)

const restoredSchema = z.object({
  name: z.string(),
  age: z.number(),
  email: z.string(),
  role: z.string(),
  tags: z.array(z.string()),
  metadata: z.object({
    active: z.boolean(),
    score: z.number().optional(),
  }),
})

console.log('\n--- Validating with restored schema ---')
const restoredValidResult = restoredSchema.safeParse(validData)
console.log('Success:', restoredValidResult.success)
if (restoredValidResult.success) {
  console.log('Data:', restoredValidResult.data)
}

console.log('\n=== Union Type ===')
const unionSchema = z.union(z.string(), z.number())
console.log('Union string:', unionSchema.safeParse('hello'))
console.log('Union number:', unionSchema.safeParse(42))
console.log('Union bool:', unionSchema.safeParse(true))

console.log('\n=== Nullable & Optional ===')
const nullableSchema = z.object({
  name: z.string(),
  nickname: z.nullable(z.string()),
  optionalField: z.optional(z.number()),
})

console.log('With all fields:', nullableSchema.safeParse({
  name: 'Bob',
  nickname: 'Bobby',
  optionalField: 42,
}))
console.log('With nulls:', nullableSchema.safeParse({
  name: 'Bob',
  nickname: null,
}))

console.log('\n=== Literal ===')
const literalSchema = z.literal('hello')
console.log('Matches:', literalSchema.safeParse('hello'))
console.log('Mismatch:', literalSchema.safeParse('world'))
