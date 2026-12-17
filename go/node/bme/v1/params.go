package v1

import (
	"fmt"
	"time"

	sdkmath "cosmossdk.io/math"
	sdk "github.com/cosmos/cosmos-sdk/types"
	"github.com/cosmos/cosmos-sdk/types/address"

	emodule "pkg.akt.dev/go/node/escrow/module"
	"pkg.akt.dev/go/sdkutil"
)

const (
	DefaultOracleOutlierThresholdBps   = uint32(150)
	DefaultSettlementEpochName         = "bme"
	DefaultCircuitBreakerWarnThreshold = uint32(9500)
	DefaultCircuitBreakerHaltThreshold = uint32(9000)
	DefaultMintSpreadBps               = uint32(25)
	DefaultSettleSpreadBps             = uint32(0)
	DefaultMinEpochBlocks              = 10
	DefaultEpochBlocksBackoffPercent   = 10
	DefaultMaxEndBlockerRecords        = 50
	DefaultMaxPendingAttempts          = uint32(3)
)

var DefaultMinMint = sdk.Coins{
	sdk.NewCoin(sdkutil.DenomUact, sdkmath.NewInt(10_000_000)),
}

var DefaultOracleTWAPWindow = time.Hour

func DefaultParams() Params {
	return Params{
		CircuitBreakerWarnThreshold: DefaultCircuitBreakerWarnThreshold,
		CircuitBreakerHaltThreshold: DefaultCircuitBreakerHaltThreshold,
		MintSpreadBps:               DefaultMintSpreadBps,
		SettleSpreadBps:             DefaultSettleSpreadBps,
		MinEpochBlocks:              DefaultMinEpochBlocks,
		EpochBlocksBackoffPercent:   DefaultEpochBlocksBackoffPercent,
		MaxEndblockerRecords:        DefaultMaxEndBlockerRecords,
		MinMint:                     DefaultMinMint,
		MaxPendingAttempts:          DefaultMaxPendingAttempts,
		// Accounts may send ACT into escrow, as deposits, and into bme, to
		// be burned. The addresses are encoded with akash's prefix, not the
		// global bech32 config.
		ActDest: []string{
			sdk.MustBech32ifyAddressBytes(sdkutil.Bech32PrefixAccAddr, address.Module(emodule.ModuleName)),
			sdk.MustBech32ifyAddressBytes(sdkutil.Bech32PrefixAccAddr, address.Module(ModuleName)),
		},
	}
}

func (p Params) Validate() error {
	if p.MinEpochBlocks <= 0 {
		return fmt.Errorf("min_epoch_blocks must be positive")
	}
	if p.CircuitBreakerWarnThreshold > 10000 {
		return fmt.Errorf("circuit_breaker_warn_threshold cannot exceed 10000")
	}
	if p.CircuitBreakerHaltThreshold > 10000 {
		return fmt.Errorf("circuit_breaker_halt_threshold cannot exceed 10000")
	}
	if p.CircuitBreakerWarnThreshold <= p.CircuitBreakerHaltThreshold {
		return fmt.Errorf("warn threshold must be greater than halt threshold")
	}
	if p.MintSpreadBps > 1000 {
		return fmt.Errorf("mint_spread_bps cannot exceed 1000 (10%%)")
	}
	if p.SettleSpreadBps > 1000 {
		return fmt.Errorf("settle_spread_bps cannot exceed 1000 (10%%)")
	}
	if p.EpochBlocksBackoffPercent > 100 {
		return fmt.Errorf("epoch_blocks_backoff cannot exceed 100%%")
	}
	if !p.MinMint.IsValid() {
		return fmt.Errorf("min_mint coins are invalid")
	}

	// Each act_dest entry must be an akash account address, listed once.
	// Entries are compared decoded, so one written in another case is the
	// same entry.
	seen := make(map[string]bool, len(p.ActDest))
	for _, dest := range p.ActDest {
		bz, err := sdk.GetFromBech32(dest, sdkutil.Bech32PrefixAccAddr)
		if err != nil {
			return fmt.Errorf("act_dest entry %q: %w", dest, err)
		}

		if err := sdk.VerifyAddressFormat(bz); err != nil {
			return fmt.Errorf("act_dest entry %q: %w", dest, err)
		}

		if seen[string(bz)] {
			return fmt.Errorf("act_dest entry %q: listed twice", dest)
		}

		seen[string(bz)] = true
	}

	return nil
}
