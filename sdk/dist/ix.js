"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.buildIxResetFrame = exports.ACCOUNT_DISC_FRAME = exports.IX_DISCRIMINATOR = void 0;
exports.mergeIxOpts = mergeIxOpts;
exports.normalizeRemaining = normalizeRemaining;
exports.createIxCreateFrame = createIxCreateFrame;
exports.createIxCloseFrame = createIxCloseFrame;
exports.createIxResetFrame = createIxResetFrame;
exports.isIxOpts = isIxOpts;
exports.buildIxLet = buildIxLet;
exports.buildIxAssert = buildIxAssert;
exports.buildIxAssertMulti = buildIxAssertMulti;
exports.createIxCpi = createIxCpi;
exports.createIxLetPatchedCpi = createIxLetPatchedCpi;
exports.createIxIfElse = createIxIfElse;
const web3_js_1 = require("@solana/web3.js");
const constants_1 = require("./constants");
Object.defineProperty(exports, "ACCOUNT_DISC_FRAME", { enumerable: true, get: function () { return constants_1.ACCOUNT_DISC_FRAME; } });
const codec_1 = require("./codec");
const frame_authority_1 = require("./frame-authority");
const layout_1 = require("./layout");
const types_1 = require("./types");
const cond_1 = require("./expr/cond");
exports.IX_DISCRIMINATOR = {
    ifxCreateFrame: Buffer.from([constants_1.IX_DISC_CREATE_FRAME]),
    ifxCloseFrame: Buffer.from([constants_1.IX_DISC_CLOSE_FRAME]),
    ifxResetFrame: Buffer.from([constants_1.IX_DISC_RESET_FRAME]),
    ifxLet: Buffer.from([constants_1.IX_DISC_LET]),
    ifxAssert: Buffer.from([constants_1.IX_DISC_ASSERT]),
    ifxAssertMulti: Buffer.from([constants_1.IX_DISC_ASSERT_MULTI]),
    ifxPatchedCpi: Buffer.from([constants_1.IX_DISC_PATCHED_CPI]),
    ifxLetPatchedCpi: Buffer.from([constants_1.IX_DISC_LET_PATCHED_CPI]),
    ifxIfElse: Buffer.from([constants_1.IX_DISC_IF_ELSE]),
};
/** Merge per-ix overrides onto scratch / planner defaults. */
function mergeIxOpts(defaults, overrides) {
    return {
        programId: overrides?.programId ?? defaults.programId ?? constants_1.DEFAULT_IFX_PROGRAM_ID,
    };
}
function normalizeRemaining(accounts) {
    if (accounts.length === 0)
        return [];
    if (accounts[0] instanceof web3_js_1.PublicKey) {
        return accounts.map((pk) => ({
            pubkey: pk,
            isSigner: false,
            isWritable: false,
        }));
    }
    return accounts;
}
/** Build `ifx_create_frame` instruction (Borsh data; no Anchor Program coder). */
function createIxCreateFrame(params) {
    const programId = params.programId ?? constants_1.DEFAULT_IFX_PROGRAM_ID;
    if (params.tapeLen < constants_1.MIN_TAPE_LEN ||
        params.tapeLen > constants_1.MAX_FRAME_TAPE_LEN) {
        throw new Error(`tapeLen must be in [${constants_1.MIN_TAPE_LEN}, ${constants_1.MAX_FRAME_TAPE_LEN}]`);
    }
    if (params.frameId.length !== 32)
        throw new Error("frameId must be 32 bytes");
    if (params.tapeLen > constants_1.RECOMMENDED_TAPE_LEN_MAX) {
        console.warn(`[ifx] create_frame tapeLen=${params.tapeLen} exceeds recommended ` +
            `${constants_1.RECOMMENDED_TAPE_LEN_MAX} — higher Frame rent and let/reset CU; prefer ` +
            `${constants_1.RECOMMENDED_TAPE_LEN_MAX} or less unless profiled`);
    }
    const [frame] = (0, layout_1.framePda)(params.payer, params.frameId, programId);
    const args = Buffer.alloc(32 + 32 + 4);
    Buffer.from(params.frameId).copy(args, 0);
    params.authority.toBuffer().copy(args, 32);
    args.writeUInt32LE(params.tapeLen, 64);
    return new web3_js_1.TransactionInstruction({
        programId,
        keys: [
            { pubkey: params.payer, isSigner: true, isWritable: true },
            { pubkey: frame, isSigner: false, isWritable: true },
            { pubkey: web3_js_1.SystemProgram.programId, isSigner: false, isWritable: false },
        ],
        data: Buffer.concat([exports.IX_DISCRIMINATOR.ifxCreateFrame, args]),
    });
}
/** `ifx_close_frame`. `destination` receives the Frame rent lamports. */
function createIxCloseFrame(frame, authority, destination, opts = {}) {
    const programId = opts.programId ?? constants_1.DEFAULT_IFX_PROGRAM_ID;
    return new web3_js_1.TransactionInstruction({
        programId,
        keys: [
            { pubkey: authority, isSigner: true, isWritable: false },
            { pubkey: frame, isSigner: false, isWritable: true },
            { pubkey: destination, isSigner: false, isWritable: true },
        ],
        data: exports.IX_DISCRIMINATOR.ifxCloseFrame,
    });
}
function createIxResetFrame(frame, authority, opts = {}) {
    const programId = opts.programId ?? constants_1.DEFAULT_IFX_PROGRAM_ID;
    return new web3_js_1.TransactionInstruction({
        programId,
        keys: [
            { pubkey: frame, isSigner: false, isWritable: true },
            ...(0, frame_authority_1.prependWriteAuthorityRemaining)(authority),
        ],
        data: exports.IX_DISCRIMINATOR.ifxResetFrame,
    });
}
function isIxOpts(value) {
    return (value !== null &&
        typeof value === "object" &&
        !Array.isArray(value) &&
        "programId" in value &&
        !("pubkey" in value));
}
/** Build `ifx_let` (used by {@link FrameScratch.ixLet}). */
function buildIxLet(frame, authority, args, remainingAccounts = [], opts = {}) {
    const programId = opts.programId ?? constants_1.DEFAULT_IFX_PROGRAM_ID;
    return new web3_js_1.TransactionInstruction({
        programId,
        keys: [
            { pubkey: frame, isSigner: false, isWritable: true },
            ...(0, frame_authority_1.prependWriteAuthorityRemaining)(authority, normalizeRemaining(remainingAccounts)),
        ],
        data: Buffer.concat([exports.IX_DISCRIMINATOR.ifxLet, (0, codec_1.encodeLetArgs)(args)]),
    });
}
exports.buildIxResetFrame = createIxResetFrame;
function buildIxAssert(frame, cond, opts = {}) {
    const programId = opts.programId ?? constants_1.DEFAULT_IFX_PROGRAM_ID;
    return new web3_js_1.TransactionInstruction({
        programId,
        keys: [{ pubkey: frame, isSigner: false, isWritable: false }],
        data: Buffer.concat([exports.IX_DISCRIMINATOR.ifxAssert, (0, codec_1.encodeExpr)((0, cond_1.toCond)(cond))]),
    });
}
/**
 * Build `ifx_assert_multi` — at least one condition; short-circuits on first failure.
 *
 * Wire allows up to {@link MAX_ASSERT_MULTI_CONDS} conditions; prefer
 * **3–10** per ix to limit tx CU (no on-chain cap). Split larger guard lists across
 * multiple ix or use N× {@link buildIxAssert}.
 */
function buildIxAssertMulti(frame, conds, opts = {}) {
    if (conds.length === 0) {
        throw new Error("ifx_assert_multi requires at least one condition");
    }
    if (conds.length > constants_1.MAX_ASSERT_MULTI_CONDS) {
        throw new Error(`ifx_assert_multi supports at most ${constants_1.MAX_ASSERT_MULTI_CONDS} conditions (got ${conds.length})`);
    }
    if (conds.length > constants_1.RECOMMENDED_ASSERT_MULTI_MAX) {
        console.warn(`[ifx] ifx_assert_multi: ${conds.length} conditions exceeds recommended ` +
            `${constants_1.RECOMMENDED_ASSERT_MULTI_MAX} per ix — split guards or expect higher tx CU`);
    }
    const programId = opts.programId ?? constants_1.DEFAULT_IFX_PROGRAM_ID;
    return new web3_js_1.TransactionInstruction({
        programId,
        keys: [{ pubkey: frame, isSigner: false, isWritable: false }],
        data: Buffer.concat([
            exports.IX_DISCRIMINATOR.ifxAssertMulti,
            (0, codec_1.encodeAssertMultiArgs)({ conds: conds.map((c) => (0, cond_1.toCond)(c)) }),
        ]),
    });
}
/** Unconditional patched CPI (`ifx_patched_cpi`); use {@link cpi}(…).build(). */
function createIxCpi(frame, built, opts = {}) {
    if (!(0, types_1.cpiRequiresPatchApply)(built.cpi)) {
        throw new Error("ifx_patched_cpi requires at least one patch; for static CPI add the target instruction to the transaction directly, or use arm.cpi(staticCpi(...).staticStep) inside ifx_if_else");
    }
    const programId = opts.programId ?? constants_1.DEFAULT_IFX_PROGRAM_ID;
    return new web3_js_1.TransactionInstruction({
        programId,
        keys: [
            { pubkey: frame, isSigner: false, isWritable: false },
            ...built.remaining,
        ],
        data: Buffer.concat([
            exports.IX_DISCRIMINATOR.ifxPatchedCpi,
            (0, codec_1.encodeCpi)(built.cpi),
        ]),
    });
}
/** Solana `set_return_data` ceiling. A let past this cannot succeed. */
const SOLANA_MAX_RETURN_DATA = 1024;
/**
 * `ifx_let_patched_cpi`: one CPI, then `let` fixed-width slices of its return data.
 *
 * Static CPI is allowed. RawPatched still needs at least one patch.
 * `lets` is non-empty; each offset is a constant `u16` and the width is `ty`.
 */
function createIxLetPatchedCpi(frame, authority, built, lets, opts = {}) {
    if (lets.length === 0 || lets.length > 255) {
        throw new Error(`ifx_let_patched_cpi requires 1..=255 return-data lets (got ${lets.length})`);
    }
    if (built.cpi.kind === "rawPatched" && !(0, types_1.cpiRequiresPatchApply)(built.cpi)) {
        throw new Error("ifx_let_patched_cpi raw CPI requires at least one patch; use staticCpi(...).staticStep when instruction data is fixed");
    }
    for (const item of lets) {
        const width = (0, layout_1.valueTypeSize)(item.ty);
        if (item.offset + width > SOLANA_MAX_RETURN_DATA) {
            throw new Error(`return-data let offset ${item.offset} + ${width} exceeds ${SOLANA_MAX_RETURN_DATA}`);
        }
    }
    const programId = opts.programId ?? constants_1.DEFAULT_IFX_PROGRAM_ID;
    return new web3_js_1.TransactionInstruction({
        programId,
        keys: [
            { pubkey: frame, isSigner: false, isWritable: true },
            ...(0, frame_authority_1.prependWriteAuthorityRemaining)(authority, built.remaining),
        ],
        data: Buffer.concat([
            exports.IX_DISCRIMINATOR.ifxLetPatchedCpi,
            (0, codec_1.encodeCpi)(built.cpi),
            (0, codec_1.encodeReturnDataLets)(lets),
        ]),
    });
}
function createIxIfElse(frame, args, remainingAccounts = [], opts = {}) {
    const programId = opts.programId ?? constants_1.DEFAULT_IFX_PROGRAM_ID;
    return new web3_js_1.TransactionInstruction({
        programId,
        keys: [
            { pubkey: frame, isSigner: false, isWritable: false },
            ...normalizeRemaining(remainingAccounts),
        ],
        data: Buffer.concat([exports.IX_DISCRIMINATOR.ifxIfElse, (0, codec_1.encodeIfElseArgs)(args)]),
    });
}
