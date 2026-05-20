import native from '../index.js'

export interface ValidationError {
  errorType: string
  message: string
  path: string
}

export interface ValidationResult<T = unknown> {
  success: boolean
  data?: T
  errors?: ValidationError[]
}

function setValidator(s: string, t: string, p?: string) { return native.zSetValidator(s, t, p ?? null) }

export class ZodSchemaInstance {
  private inner: any
  private schemaJson: string
  constructor(schemaJson: string) { this.schemaJson = schemaJson; this.inner = new native.ZodSchemaJs(schemaJson) }
  parse<T = unknown>(data: unknown): T {
    const r = this.inner.parse(data)
    if (!r.success) throw new ZodError(r.errors!)
    return r.data as T
  }
  safeParse<T = unknown>(data: unknown): ValidationResult<T> {
    const r = this.inner.safeParse(data)
    return { success: r.success, data: r.success ? r.data as T : undefined, errors: r.errors ?? undefined }
  }
  toJSON(): string { return this.schemaJson }
}

abstract class ZodBase {
  protected schema: string
  protected instance: ZodSchemaInstance | null = null
  constructor(schema: string) { this.schema = schema }
  protected cached(): ZodSchemaInstance {
    if (!this.instance) this.instance = new ZodSchemaInstance(this.schema)
    return this.instance
  }
  protected addC(type: string, val?: string): this {
    this.schema = native.zAddConstraint(this.schema, type, val ?? '')
    this.instance = null; return this
  }
  protected addV(type: string, param?: string): this {
    this.schema = setValidator(this.schema, type, param)
    this.instance = null; return this
  }
  describe(desc: string): this { return this.addC('description', desc) }
  toJSON(): string { return this.schema }
  parse<T = unknown>(data: unknown): T { return this.cached().parse(data) }
  safeParse<T = unknown>(data: unknown): ValidationResult<T> { return this.cached().safeParse(data) }
  optional(): ZodOptional { return new ZodOptional(this.schema) }
  nullable(): ZodNullable { return new ZodNullable(this.schema) }
}

export class ZodString extends ZodBase {
  constructor() { super(native.zString()) }
  min(n: number): ZodString { return this.addC('min_length', String(n)) }
  max(n: number): ZodString { return this.addC('max_length', String(n)) }
  regex(p: string): ZodString { return this.addC('regex', p) }
  length(n: number): ZodString { return this.min(n).max(n) }
  nonempty(): ZodString { return this.addC('nonempty') }
  email() { return this.addV('email') }
  url() { return this.addV('url') }
  uuid() { return this.addV('uuid') }
  uuidv4() { return this.addV('uuidv4') }
  uuidv7() { return this.addV('uuidv7') }
  date() { return this.addV('date') }
  datetime() { return this.addV('datetime') }
  time() { return this.addV('time') }
  ip() { return this.addV('ip') }
  ipv4() { return this.addV('ipv4') }
  ipv6() { return this.addV('ipv6') }
  creditCard() { return this.addV('credit_card') }
  phone() { return this.addV('phone') }
  hexColor() { return this.addV('hex_color') }
  emoji() { return this.addV('emoji') }
  base64() { return this.addV('base64') }
  cuid() { return this.addV('cuid') }
  cuid2() { return this.addV('cuid2') }
  nanoid() { return this.addV('nanoid') }
  startsWith(s: string) { return this.addV('startsWith', s) }
  endsWith(s: string) { return this.addV('endsWith', s) }
  includes(s: string) { return this.addV('includes', s) }
  trim(): ZodString { return this.addC('coerce', 'trim') }
  toLowerCase(): ZodString { return this.addC('coerce', 'lowercase') }
  toUpperCase(): ZodString { return this.addC('coerce', 'uppercase') }
  default(val: string): ZodString { this.schema = native.zSetDefault(this.schema, JSON.stringify(val)); this.instance = null; return this }
  catch(val: string): ZodString { this.schema = native.zSetCatch(this.schema, JSON.stringify(val)); this.instance = null; return this }
}

export class ZodNumber extends ZodBase {
  constructor() { super(native.zNumber()) }
  min(n: number): ZodNumber { return this.addC('min', String(n)) }
  max(n: number): ZodNumber { return this.addC('max', String(n)) }
  gt(n: number): ZodNumber { return this.min(n + (n >= 0 ? fudge(n) : -fudge(n))) }
  gte(n: number): ZodNumber { return this.min(n) }
  lt(n: number): ZodNumber { return this.max(n - (n >= 0 ? fudge(n) : -fudge(n))) }
  lte(n: number): ZodNumber { return this.max(n) }
  positive(): ZodNumber { return this.addC('positive') }
  negative(): ZodNumber { return this.addC('negative') }
  nonnegative(): ZodNumber { return this.addC('nonnegative') }
  nonpositive(): ZodNumber { return this.addC('nonpositive') }
  multipleOf(n: number): ZodNumber { return this.addC('multiple_of', String(n)) }
  finite(): ZodNumber { return this.addC('finite') }
  safe(): ZodNumber { return this.addC('safe') }
  int(): ZodInteger { return new ZodInteger(this.schema) }
  default(val: number): ZodNumber { this.schema = native.zSetDefault(this.schema, JSON.stringify(val)); this.instance = null; return this }
  catch(val: number): ZodNumber { this.schema = native.zSetCatch(this.schema, JSON.stringify(val)); this.instance = null; return this }
}
function fudge(n: number): number { return Math.abs(n) * Number.EPSILON + Number.EPSILON }

export class ZodInteger extends ZodBase {
  constructor(s?: string) {
    const schema = s ? native.zToInteger(s) : native.zInteger()
    super(schema)
  }
  min(n: number): ZodInteger { return this.addC('min', String(n)) }
  max(n: number): ZodInteger { return this.addC('max', String(n)) }
  positive(): ZodInteger { return this.addC('positive') }
  negative(): ZodInteger { return this.addC('negative') }
  nonnegative(): ZodInteger { return this.addC('nonnegative') }
  nonpositive(): ZodInteger { return this.addC('nonpositive') }
  multipleOf(n: number): ZodInteger { return this.addC('multiple_of', String(n)) }
  default(val: number): ZodInteger { this.schema = native.zSetDefault(this.schema, JSON.stringify(val)); this.instance = null; return this }
  catch(val: number): ZodInteger { this.schema = native.zSetCatch(this.schema, JSON.stringify(val)); this.instance = null; return this }
}

export class ZodBoolean extends ZodBase {
  constructor() { super(native.zBoolean()) }
  default(val: boolean): ZodBoolean { this.schema = native.zSetDefault(this.schema, JSON.stringify(val)); this.instance = null; return this }
  catch(val: boolean): ZodBoolean { this.schema = native.zSetCatch(this.schema, JSON.stringify(val)); this.instance = null; return this }
}

export class ZodNullable extends ZodBase {
  constructor(s: string) { super(native.zNullable(s)) }
  parse<T = unknown>(data: unknown): T { if (data === null) return null as T; return this.cached().parse(data) }
}
export class ZodOptional extends ZodBase {
  constructor(s: string) { super(native.zOptional(s)) }
  parse<T = unknown>(data: unknown): T { if (data === undefined || data === null) return undefined as T; return this.cached().parse(data) }
}

export class ZodArray<T = unknown> extends ZodBase {
  constructor(itemSchema: string) { super(native.zArray(itemSchema)) }
  min(n: number): ZodArray<T> { return this.addC('min_length', String(n)) }
  max(n: number): ZodArray<T> { return this.addC('max_length', String(n)) }
  length(n: number): ZodArray<T> { return this.min(n).max(n) }
  nonempty(): ZodArray<T> { return this.addC('nonempty') }
}

export type AnyZodType = ZodString | ZodNumber | ZodInteger | ZodBoolean | ZodNullable | ZodOptional | ZodArray | ZodObject | ZodEnum | ZodUnion | ZodLiteral
export type ZodRawShape = Record<string, AnyZodType>

export class ZodObject<T extends ZodRawShape = ZodRawShape> extends ZodBase {
  private shapeDef: T
  constructor(shape: T) {
    super('')
    this.shapeDef = shape
    const fields = Object.entries(shape).map(([k, v]) => [k, v.toJSON()])
    this.schema = native.zObject(JSON.stringify(fields))
  }
  get shape(): T { return this.shapeDef }
  pick<K extends keyof T>(keys: K[]): ZodObject<{ [P in K]: T[P] }> {
    const s = native.zPick(this.schema, keys as string[])
    const o = new ZodObject({} as any); o.schema = s; return o as any
  }
  omit<K extends keyof T>(keys: K[]): ZodObject<{ [P in Exclude<keyof T, K>]: T[P] }> {
    const s = native.zOmit(this.schema, keys as string[])
    const o = new ZodObject({} as any); o.schema = s; return o as any
  }
  partial(): ZodObject<{ [K in keyof T]: ZodOptional }> {
    const s = native.zPartial(this.schema)
    const o = new ZodObject({} as any); o.schema = s; return o as any
  }
  required(): ZodObject<T> {
    const s = native.zRequired(this.schema)
    const o = new ZodObject({} as any); o.schema = s; return o as any
  }
  extend<U extends ZodRawShape>(shape: U): ZodObject<T & U> {
    const fields = Object.entries(shape).map(([k, v]) => [k, v.toJSON()])
    const s = native.zExtend(this.schema, JSON.stringify(fields))
    const o = new ZodObject({} as any); o.schema = s; return o as any
  }
  default(val: Record<string, unknown>): ZodObject<T> { this.schema = native.zSetDefault(this.schema, JSON.stringify(val)); this.instance = null; return this }
  catch(val: Record<string, unknown>): ZodObject<T> { this.schema = native.zSetCatch(this.schema, JSON.stringify(val)); this.instance = null; return this }
}

export class ZodEnum extends ZodBase {
  constructor(variants: string[]) { super(native.zEnum(variants)) }
}
export class ZodUnion extends ZodBase {
  constructor(schemas: string[]) { super(native.zUnion(schemas)) }
}
export class ZodLiteral extends ZodBase {
  constructor(value: unknown) { super(native.zLiteral(JSON.stringify(value))) }
}

export class ZodError extends Error {
  public issues: ValidationError[]
  constructor(issues: ValidationError[]) {
    super(issues.map(i => i.message).join('; '))
    this.name = 'ZodError'; this.issues = issues
  }
}

export function fromBuffer(buffer: Buffer): string { return native.zSchemaFromBuffer(buffer) }
export function toBuffer(schema: string): Buffer { return native.zSchemaToBuffer(schema) }
export function encodeToArrow(dataJson: string, schemaJson: string): Buffer { return native.zEncodeToArrow(dataJson, schemaJson) }
export function decodeFromArrow(buffer: Buffer): string { return native.zDecodeFromArrow(buffer) }
export function getArrowSchema(schemaJson: string): string { return native.zGetArrowSchema(schemaJson) }
export function generateTypes(schemaJson: string, typeName: string): string { return native.zGenerateTypes(schemaJson, typeName) }
export function toJsonSchema(schemaJson: string): string { return native.zSchemaToJsonSchema(schemaJson) }
export function infer<T>(schema: ZodSchemaInstance | AnyZodType): string {
  return generateTypes(schema instanceof ZodSchemaInstance ? schema.toJSON() : schema.toJSON(), 'InferredType')
}
export function writeTypeFile(schema: string, typeName: string, filePath?: string): string {
  const types = generateTypes(schema, typeName)
  if (filePath) { try { require('fs').writeFileSync(filePath, types, 'utf-8'); return `Written to ${filePath}` } catch { return types } }
  return types
}

export const z = {
  string: () => new ZodString(),
  number: () => new ZodNumber(),
  integer: () => new ZodInteger(),
  boolean: () => new ZodBoolean(),
  null: () => native.zNull(),
  optional: (s: AnyZodType): ZodOptional => new ZodOptional(s.toJSON()),
  nullable: (s: AnyZodType): ZodNullable => new ZodNullable(s.toJSON()),
  array: <T = unknown>(s: AnyZodType): ZodArray<T> => new ZodArray<T>(s.toJSON()),
  object: <T extends ZodRawShape>(s: T): ZodObject<T> => new ZodObject(s),
  enum: (v: string[]): ZodEnum => new ZodEnum(v),
  union: (...s: AnyZodType[]): ZodUnion => new ZodUnion(s.map(x => x.toJSON())),
  literal: <T>(v: T): ZodLiteral => new ZodLiteral(v),
  any: () => native.zAny(),
  unknown: () => native.zUnknown(),
  fromBuffer, toBuffer, generateTypes, toJsonSchema, infer, writeTypeFile,
  encodeToArrow, decodeFromArrow, getArrowSchema,
}
