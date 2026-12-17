package v1_test

import (
	"bytes"
	"strings"
	"testing"

	sdk "github.com/cosmos/cosmos-sdk/types"
	"github.com/stretchr/testify/require"

	bmev1 "pkg.akt.dev/go/node/bme/v1"
)

// The default act_dest lists the escrow and bme module accounts, as they are
// on mainnet. Validate requires akash account addresses, each listed once.
func TestParamsActDest(t *testing.T) {
	const escrow = "akash14pphss726thpwws3yc458hggufynm9x77l4l2u"

	require.Equal(t, []string{
		escrow,
		"akash1klpwzlvfnw7j8gtdd0cuu9vaw9ermsmd37sg55",
	}, bmev1.DefaultParams().ActDest)

	other := bytes.Repeat([]byte{9}, 20)

	tests := []struct {
		name    string
		dest    []string
		wantErr string
	}{
		{name: "empty", dest: []string{}},
		{name: "another account", dest: append(bmev1.DefaultParams().ActDest, sdk.MustBech32ifyAddressBytes("akash", other))},
		{name: "not bech32", dest: []string{"akash1invalid"}, wantErr: "act_dest entry"},
		{name: "other chain", dest: []string{sdk.MustBech32ifyAddressBytes("cosmos", other)}, wantErr: "act_dest entry"},
		{name: "validator operator", dest: []string{sdk.MustBech32ifyAddressBytes("akashvaloper", other)}, wantErr: "act_dest entry"},
		{name: "listed twice", dest: []string{escrow, escrow}, wantErr: "listed twice"},
		{name: "listed twice in another case", dest: []string{escrow, strings.ToUpper(escrow)}, wantErr: "listed twice"},
	}

	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			params := bmev1.DefaultParams()
			params.ActDest = tc.dest

			err := params.Validate()
			if tc.wantErr == "" {
				require.NoError(t, err)
				return
			}

			require.ErrorContains(t, err, tc.wantErr)
		})
	}
}

func TestParamsValidate(t *testing.T) {
	tests := []struct {
		name      string
		params    bmev1.Params
		expectErr bool
		errMsg    string
	}{
		{
			name:      "default params are valid",
			params:    bmev1.DefaultParams(),
			expectErr: false,
		},
		{
			name: "min_epoch_blocks is zero",
			params: bmev1.Params{
				MinEpochBlocks:              0,
				CircuitBreakerWarnThreshold: 9500,
				CircuitBreakerHaltThreshold: 9000,
				MintSpreadBps:               25,
				SettleSpreadBps:             0,
			},
			expectErr: true,
			errMsg:    "min_epoch_blocks must be positive",
		},
		{
			name: "min_epoch_blocks is negative",
			params: bmev1.Params{
				MinEpochBlocks:              -100,
				CircuitBreakerWarnThreshold: 9500,
				CircuitBreakerHaltThreshold: 9000,
				MintSpreadBps:               25,
				SettleSpreadBps:             0,
			},
			expectErr: true,
			errMsg:    "min_epoch_blocks must be positive",
		},
		{
			name: "circuit_breaker_warn_threshold exceeds 10000",
			params: bmev1.Params{
				MinEpochBlocks:              100,
				CircuitBreakerWarnThreshold: 10001,
				CircuitBreakerHaltThreshold: 9000,
				MintSpreadBps:               25,
				SettleSpreadBps:             0,
			},
			expectErr: true,
			errMsg:    "circuit_breaker_warn_threshold cannot exceed 10000",
		},
		{
			name: "circuit_breaker_halt_threshold exceeds 10000",
			params: bmev1.Params{
				MinEpochBlocks:              100,
				CircuitBreakerWarnThreshold: 9500,
				CircuitBreakerHaltThreshold: 10001,
				MintSpreadBps:               25,
				SettleSpreadBps:             0,
			},
			expectErr: true,
			errMsg:    "circuit_breaker_halt_threshold cannot exceed 10000",
		},
		{
			name: "warn threshold not greater than halt threshold (equal)",
			params: bmev1.Params{
				MinEpochBlocks:              100,
				CircuitBreakerWarnThreshold: 9000,
				CircuitBreakerHaltThreshold: 9000,
				MintSpreadBps:               25,
				SettleSpreadBps:             0,
			},
			expectErr: true,
			errMsg:    "warn threshold must be greater than halt threshold",
		},
		{
			name: "warn threshold not greater than halt threshold (less)",
			params: bmev1.Params{
				MinEpochBlocks:              100,
				CircuitBreakerWarnThreshold: 8000,
				CircuitBreakerHaltThreshold: 9000,
				MintSpreadBps:               25,
				SettleSpreadBps:             0,
			},
			expectErr: true,
			errMsg:    "warn threshold must be greater than halt threshold",
		},
		{
			name: "mint_spread_bps exceeds 1000",
			params: bmev1.Params{
				MinEpochBlocks:              100,
				CircuitBreakerWarnThreshold: 9500,
				CircuitBreakerHaltThreshold: 9000,
				MintSpreadBps:               1001,
				SettleSpreadBps:             0,
			},
			expectErr: true,
			errMsg:    "mint_spread_bps cannot exceed 1000 (10%)",
		},
		{
			name: "settle_spread_bps exceeds 1000",
			params: bmev1.Params{
				MinEpochBlocks:              100,
				CircuitBreakerWarnThreshold: 9500,
				CircuitBreakerHaltThreshold: 9000,
				MintSpreadBps:               25,
				SettleSpreadBps:             1001,
			},
			expectErr: true,
			errMsg:    "settle_spread_bps cannot exceed 1000 (10%)",
		},
		{
			name: "circuit breaker thresholds at max valid values",
			params: bmev1.Params{
				MinEpochBlocks:              100,
				CircuitBreakerWarnThreshold: 10000,
				CircuitBreakerHaltThreshold: 9999,
				MintSpreadBps:               25,
				SettleSpreadBps:             0,
			},
			expectErr: false,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			err := tt.params.Validate()
			if tt.expectErr {
				require.Error(t, err)
				require.Contains(t, err.Error(), tt.errMsg)
			} else {
				require.NoError(t, err)
			}
		})
	}
}
