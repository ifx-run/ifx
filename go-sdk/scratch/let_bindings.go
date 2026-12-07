package scratch

import (
	"fmt"

	"github.com/ifx-run/ifx/go-sdk/binding"
	"github.com/ifx-run/ifx/go-sdk/constants"
	"github.com/ifx-run/ifx/go-sdk/typed"
)

func (s *FrameScratch) letOneAccount(tag uint8, account interface{}) (typed.ScratchValue, error) {
	meta := toLetMeta(account)
	return s.plan(binding.AccountIndex{Tag: tag, AccountIndex: 0}, []typed.AccountMeta{meta})
}

func (s *FrameScratch) letToken2022(tag uint8, account interface{}) (typed.ScratchValue, error) {
	return s.letOneAccount(tag, account)
}

// SplTokenDelegatedAmount reads SPL token account delegated amount.
func (s *FrameScratch) SplTokenDelegatedAmount(account interface{}) (typed.ScratchValue, error) {
	return s.letOneAccount(constants.LetTagSplTokenAccountDelegatedAmount, account)
}

// SplTokenAccountState reads SPL token account state byte.
func (s *FrameScratch) SplTokenAccountState(account interface{}) (typed.ScratchValue, error) {
	return s.letOneAccount(constants.LetTagSplTokenAccountState, account)
}

// SplMintSupply reads SPL mint supply.
func (s *FrameScratch) SplMintSupply(account interface{}) (typed.ScratchValue, error) {
	return s.letOneAccount(constants.LetTagSplMintSupply, account)
}

func (s *FrameScratch) ClockEpochStartTimestamp() (typed.ScratchValue, error) {
	return s.plan(binding.SysvarClockEpochStartTimestamp(), nil)
}

func (s *FrameScratch) ClockEpoch() (typed.ScratchValue, error) {
	return s.plan(binding.SysvarClockEpoch(), nil)
}

func (s *FrameScratch) ClockLeaderScheduleEpoch() (typed.ScratchValue, error) {
	return s.plan(binding.SysvarClockLeaderScheduleEpoch(), nil)
}

func (s *FrameScratch) SplToken2022Amount(account interface{}) (typed.ScratchValue, error) {
	return s.letToken2022(constants.LetTagSplToken2022AccountAmount, account)
}

func (s *FrameScratch) SplToken2022DelegatedAmount(account interface{}) (typed.ScratchValue, error) {
	return s.letToken2022(constants.LetTagSplToken2022AccountDelegatedAmount, account)
}

func (s *FrameScratch) SplToken2022AccountState(account interface{}) (typed.ScratchValue, error) {
	return s.letToken2022(constants.LetTagSplToken2022AccountState, account)
}

func (s *FrameScratch) SplToken2022TransferFeeWithheld(account interface{}) (typed.ScratchValue, error) {
	return s.letToken2022(constants.LetTagSplToken2022AccountTransferFeeWithheld, account)
}

func (s *FrameScratch) SplToken2022MintSupply(account interface{}) (typed.ScratchValue, error) {
	return s.letToken2022(constants.LetTagSplToken2022MintSupply, account)
}

func (s *FrameScratch) SplToken2022MintDecimals(account interface{}) (typed.ScratchValue, error) {
	return s.letToken2022(constants.LetTagSplToken2022MintDecimals, account)
}

func (s *FrameScratch) SplToken2022MintTransferFeeBasisPoints(account interface{}) (typed.ScratchValue, error) {
	return s.letToken2022(constants.LetTagSplToken2022MintTransferFeeBasisPoints, account)
}

func (s *FrameScratch) SplToken2022MintTransferFeeMaximum(account interface{}) (typed.ScratchValue, error) {
	return s.letToken2022(constants.LetTagSplToken2022MintTransferFeeMaximum, account)
}

func (s *FrameScratch) SplToken2022MintWithheldAmount(account interface{}) (typed.ScratchValue, error) {
	return s.letToken2022(constants.LetTagSplToken2022MintWithheldAmount, account)
}

func (s *FrameScratch) SplToken2022MintDefaultAccountState(account interface{}) (typed.ScratchValue, error) {
	return s.letToken2022(constants.LetTagSplToken2022MintDefaultAccountState, account)
}

func (s *FrameScratch) LetAccountKey(account interface{}) (typed.ScratchValue, error) {
	return s.letOneAccount(constants.LetTagAccountKey, account)
}

func (s *FrameScratch) LetConstPubkey(bytes [32]byte) (typed.ScratchValue, error) {
	return s.plan(binding.ConstPubkeyLiteral(bytes), nil)
}

func (s *FrameScratch) LetFrameGeneration() (typed.ScratchValue, error) {
	return s.plan(binding.FrameGeneration(), nil)
}

func (s *FrameScratch) LetFrameIndexCount() (typed.ScratchValue, error) {
	return s.plan(binding.FrameIndexCount(), nil)
}

// LetFrameAuthority reads Frame.authority (no remaining account).
func (s *FrameScratch) LetFrameAuthority() (typed.ScratchValue, error) {
	return s.plan(binding.FrameAuthority(), nil)
}

// LetForeignFrameValue copies source from another Ifx Frame. Type comes from source, not the wire.
// account must be that Frame and must not be this instruction's frame.
func (s *FrameScratch) LetForeignFrameValue(account interface{}, source typed.ScratchValue) (typed.ScratchValue, error) {
	if source.Ty == "" {
		return typed.ScratchValue{}, fmt.Errorf("foreignFrameValue requires a typed source ScratchValue")
	}
	meta := toLetMeta(account)
	return s.planWithTy(binding.ForeignFrameValueAt(0, source.Index), []typed.AccountMeta{meta}, source.Ty)
}

// LetForeignFrameGeneration reads a foreign Frame's generation.
func (s *FrameScratch) LetForeignFrameGeneration(account interface{}) (typed.ScratchValue, error) {
	return s.letOneAccount(constants.LetTagForeignFrameGeneration, account)
}

// LetForeignFrameIndexCount reads a foreign Frame's index_count.
func (s *FrameScratch) LetForeignFrameIndexCount(account interface{}) (typed.ScratchValue, error) {
	return s.letOneAccount(constants.LetTagForeignFrameIndexCount, account)
}

// LetForeignFrameAuthority reads a foreign Frame's authority.
func (s *FrameScratch) LetForeignFrameAuthority(account interface{}) (typed.ScratchValue, error) {
	return s.letOneAccount(constants.LetTagForeignFrameAuthority, account)
}
