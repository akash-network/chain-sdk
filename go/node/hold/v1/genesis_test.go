package v1_test

import (
	"bytes"
	"strings"
	"testing"

	sdk "github.com/cosmos/cosmos-sdk/types"
	"github.com/stretchr/testify/require"

	types "pkg.akt.dev/go/node/hold/v1"
	"pkg.akt.dev/go/sdkutil"
)

func testAddress(b byte) string {
	return sdk.AccAddress(bytes.Repeat([]byte{b}, 20)).String()
}

func TestGenesisStateValidate(t *testing.T) {
	a := testAddress(1)
	b := testAddress(2)
	held := sdk.NewCoins(sdk.NewInt64Coin(sdkutil.DenomUakt, 5), sdk.NewInt64Coin(sdkutil.DenomUact, 7))

	state := func(wallets []string, balances ...types.Balance) *types.GenesisState {
		g := types.DefaultGenesisState()
		g.PendingWallets = wallets
		g.Balances = balances

		return g
	}

	valid := []struct {
		name  string
		state *types.GenesisState
	}{
		{name: "default", state: types.DefaultGenesisState()},
		{name: "wallets and balances", state: state([]string{a, b}, types.Balance{Address: a, Coins: held})},
	}

	for _, tc := range valid {
		t.Run(tc.name, func(t *testing.T) {
			require.NoError(t, tc.state.Validate())
		})
	}

	invalid := []struct {
		name  string
		state *types.GenesisState
	}{
		{name: "malformed wallet", state: state([]string{"akash1bad"})},
		{name: "duplicate wallet", state: state([]string{a, a})},
		{name: "case variant of a wallet", state: state([]string{a, strings.ToUpper(a)})},
		{name: "malformed balance address", state: state(nil, types.Balance{Address: "akash1bad", Coins: held})},
		{name: "duplicate balance address", state: state(nil, types.Balance{Address: a, Coins: held}, types.Balance{Address: a, Coins: held})},
		{name: "empty balance", state: state(nil, types.Balance{Address: a, Coins: sdk.Coins{}})},
		{name: "unsorted coins", state: state(nil, types.Balance{Address: a, Coins: sdk.Coins{
			sdk.NewInt64Coin(sdkutil.DenomUakt, 5),
			sdk.NewInt64Coin(sdkutil.DenomUact, 7),
		}})},
		{name: "zero coin", state: state(nil, types.Balance{Address: a, Coins: sdk.Coins{sdk.NewInt64Coin(sdkutil.DenomUakt, 0)}})},
	}

	for _, tc := range invalid {
		t.Run(tc.name, func(t *testing.T) {
			require.ErrorIs(t, tc.state.Validate(), types.ErrInvalidGenesis)
		})
	}
}
