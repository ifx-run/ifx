package scratch

import (
	"fmt"

	"github.com/gagliardetto/solana-go"
	"github.com/ifx-run/ifx/go-sdk/binding"
	"github.com/ifx-run/ifx/go-sdk/codec"
	"github.com/ifx-run/ifx/go-sdk/expr"
	"github.com/ifx-run/ifx/go-sdk/typed"
)

// LetBuilder plans multi-binding ifx_let with deduped remaining accounts.
type LetBuilder struct {
	scratch      *FrameScratch
	accounts     []typed.AccountMeta
	indexByKey   map[string]int
	bindings     []typed.ScratchValue
}

// FinishResult holds let ix components.
type FinishResult struct {
	Args      codec.LetArgs
	Bindings  []typed.ScratchValue
	Remaining []typed.AccountMeta
	Scratch   *FrameScratch
}

func (b *LetBuilder) AccountIndex(account interface{}) int {
	meta := toLetMeta(account)
	if idx, ok := b.indexByKey[meta.Pubkey]; ok {
		b.accounts[idx] = mergeMeta(b.accounts[idx], meta)
		return idx
	}
	idx := len(b.accounts)
	b.indexByKey[meta.Pubkey] = idx
	b.accounts = append(b.accounts, meta)
	return idx
}

func (b *LetBuilder) push(sv typed.ScratchValue) typed.ScratchValue {
	b.bindings = append(b.bindings, sv)
	return sv
}

func (b *LetBuilder) LetEval(e expr.Input) (typed.ScratchValue, error) {
	sv, err := b.scratch.LetEval(e)
	if err != nil {
		return typed.ScratchValue{}, err
	}
	return b.push(sv), nil
}

func (b *LetBuilder) LetConstU64(n uint64) (typed.ScratchValue, error) {
	sv, err := b.scratch.LetConstU64(n)
	if err != nil {
		return typed.ScratchValue{}, err
	}
	return b.push(sv), nil
}

func (b *LetBuilder) Lamports(account interface{}) (typed.ScratchValue, error) {
	i := b.AccountIndex(account)
	sv, err := b.scratch.PlanAtRemainingIndex(binding.AccountLamports(0), uint8(i))
	if err != nil {
		return typed.ScratchValue{}, err
	}
	return b.push(sv), nil
}

func (b *LetBuilder) DataLen(account interface{}) (typed.ScratchValue, error) {
	i := b.AccountIndex(account)
	sv, err := b.scratch.PlanAtRemainingIndex(binding.AccountDataLen(0), uint8(i))
	if err != nil {
		return typed.ScratchValue{}, err
	}
	return b.push(sv), nil
}

func (b *LetBuilder) LetAccountKey(account interface{}) (typed.ScratchValue, error) {
	i := b.AccountIndex(account)
	sv, err := b.scratch.PlanAtRemainingIndex(binding.AccountKey(0), uint8(i))
	if err != nil {
		return typed.ScratchValue{}, err
	}
	return b.push(sv), nil
}

func (b *LetBuilder) LetConstPubkey(bytes [32]byte) (typed.ScratchValue, error) {
	sv, err := b.scratch.LetConstPubkey(bytes)
	if err != nil {
		return typed.ScratchValue{}, err
	}
	return b.push(sv), nil
}

func (b *LetBuilder) FrameGeneration() (typed.ScratchValue, error) {
	sv, err := b.scratch.LetFrameGeneration()
	if err != nil {
		return typed.ScratchValue{}, err
	}
	return b.push(sv), nil
}

func (b *LetBuilder) FrameIndexCount() (typed.ScratchValue, error) {
	sv, err := b.scratch.LetFrameIndexCount()
	if err != nil {
		return typed.ScratchValue{}, err
	}
	return b.push(sv), nil
}

// FrameAuthority reads Frame.authority (no remaining account).
func (b *LetBuilder) FrameAuthority() (typed.ScratchValue, error) {
	sv, err := b.scratch.LetFrameAuthority()
	if err != nil {
		return typed.ScratchValue{}, err
	}
	return b.push(sv), nil
}

// ForeignFrameValue copies source from another Ifx Frame (planned by another FrameScratch).
// The foreign Frame pubkey, binding slot, and type all come from source.
func (b *LetBuilder) ForeignFrameValue(source typed.ScratchValue) (typed.ScratchValue, error) {
	if source.Frame == "" {
		return typed.ScratchValue{}, fmt.Errorf("ForeignFrameValue requires a ScratchValue planned by another FrameScratch (missing source.Frame); for external frames use ForeignFrameValueAt")
	}
	if source.Frame == b.scratch.Frame.String() {
		return typed.ScratchValue{}, fmt.Errorf("ForeignFrameValue cannot target the same Frame (on-chain ForeignFrameIsSelf)")
	}
	if source.Ty == "" {
		return typed.ScratchValue{}, fmt.Errorf("ForeignFrameValue requires a typed source ScratchValue")
	}
	i := b.AccountIndex(typed.AccountMeta{Pubkey: source.Frame})
	sv, err := b.scratch.planWithTy(binding.ForeignFrameValueAt(uint8(i), source.Index), nil, source.Ty)
	if err != nil {
		return typed.ScratchValue{}, err
	}
	return b.push(sv), nil
}

// ForeignFrameValueAt is a low-level escape hatch to copy raw valueIndex with known type ty
// from an external Ifx Frame whose planner is not in this process. Prefer ForeignFrameValue.
func (b *LetBuilder) ForeignFrameValueAt(account interface{}, valueIndex uint8, ty typed.IfxTy) (typed.ScratchValue, error) {
	if ty == "" {
		return typed.ScratchValue{}, fmt.Errorf("ForeignFrameValueAt requires a non-empty ty")
	}
	meta := toLetMeta(account)
	if meta.Pubkey == b.scratch.Frame.String() {
		return typed.ScratchValue{}, fmt.Errorf("ForeignFrameValueAt cannot target the same Frame (on-chain ForeignFrameIsSelf)")
	}
	i := b.AccountIndex(account)
	sv, err := b.scratch.planWithTy(binding.ForeignFrameValueAt(uint8(i), valueIndex), nil, ty)
	if err != nil {
		return typed.ScratchValue{}, err
	}
	return b.push(sv), nil
}

// ForeignFrameGeneration reads a foreign Frame's generation.
func (b *LetBuilder) ForeignFrameGeneration(account interface{}) (typed.ScratchValue, error) {
	i := b.AccountIndex(account)
	sv, err := b.scratch.PlanAtRemainingIndex(binding.ForeignFrameGeneration(0), uint8(i))
	if err != nil {
		return typed.ScratchValue{}, err
	}
	return b.push(sv), nil
}

// ForeignFrameIndexCount reads a foreign Frame's index_count.
func (b *LetBuilder) ForeignFrameIndexCount(account interface{}) (typed.ScratchValue, error) {
	i := b.AccountIndex(account)
	sv, err := b.scratch.PlanAtRemainingIndex(binding.ForeignFrameIndexCount(0), uint8(i))
	if err != nil {
		return typed.ScratchValue{}, err
	}
	return b.push(sv), nil
}

// ForeignFrameAuthority reads a foreign Frame's authority.
func (b *LetBuilder) ForeignFrameAuthority(account interface{}) (typed.ScratchValue, error) {
	i := b.AccountIndex(account)
	sv, err := b.scratch.PlanAtRemainingIndex(binding.ForeignFrameAuthority(0), uint8(i))
	if err != nil {
		return typed.ScratchValue{}, err
	}
	return b.push(sv), nil
}

func (b *LetBuilder) AccountDataSlice(account, expectedOwner interface{}, ty typed.IfxTy, offset uint32) (typed.ScratchValue, error) {
	dataIdx := b.AccountIndex(account)
	ownerIdx := b.AccountIndex(expectedOwner)
	tag, err := typed.ValueTypeTag(ty)
	if err != nil {
		return typed.ScratchValue{}, err
	}
	sv, err := b.scratch.plan(binding.AccountDataSlice{
		ValueTypeTag:         tag,
		AccountIndex:         uint8(dataIdx),
		Offset:               offset,
		ExpectedProgramOwner: uint8(ownerIdx),
	}, nil)
	if err != nil {
		return typed.ScratchValue{}, err
	}
	return b.push(sv), nil
}

func (b *LetBuilder) SplTokenAmount(account interface{}) (typed.ScratchValue, error) {
	i := b.AccountIndex(account)
	sv, err := b.scratch.PlanAtRemainingIndex(binding.SplTokenAccountAmount(0), uint8(i))
	if err != nil {
		return typed.ScratchValue{}, err
	}
	return b.push(sv), nil
}

func (b *LetBuilder) ClockSlot() (typed.ScratchValue, error) {
	sv, err := b.scratch.ClockSlot()
	if err != nil {
		return typed.ScratchValue{}, err
	}
	return b.push(sv), nil
}

func (b *LetBuilder) RentMinimumBalance(dataLen uint32) (typed.ScratchValue, error) {
	sv, err := b.scratch.RentMinimumBalance(dataLen)
	if err != nil {
		return typed.ScratchValue{}, err
	}
	return b.push(sv), nil
}

// Finish returns wire args and remaining accounts.
func (b *LetBuilder) Finish() FinishResult {
	return FinishResult{
		Args:      ToLetArgs(b.bindings),
		Bindings:  append([]typed.ScratchValue(nil), b.bindings...),
		Remaining: append([]typed.AccountMeta(nil), b.accounts...),
		Scratch:   b.scratch,
	}
}

// RemainingPubkeys converts remaining to solana public keys for ix.BuildLet.
func (r FinishResult) RemainingPubkeys() []solana.PublicKey {
	out := make([]solana.PublicKey, len(r.Remaining))
	for i, m := range r.Remaining {
		out[i] = solana.MustPublicKeyFromBase58(m.Pubkey)
	}
	return out
}

// BuildIx returns ifx_let for this batch.
func (b *LetBuilder) BuildIx() (solana.Instruction, error) {
	return b.scratch.IxLet(b)
}
