package v1_test

import (
	"slices"
	"strconv"
	"testing"

	sdk "github.com/cosmos/cosmos-sdk/types"
	distrtypes "github.com/cosmos/cosmos-sdk/x/distribution/types"
	"github.com/stretchr/testify/require"

	dv1beta4 "pkg.akt.dev/go/node/deployment/v1beta4"
	types "pkg.akt.dev/go/node/hold/v1"
	mv1beta5 "pkg.akt.dev/go/node/market/v1beta5"
)

func TestDefaultParams(t *testing.T) {
	params := types.DefaultParams()

	require.Equal(t, []string{
		sdk.MsgTypeURL(&dv1beta4.MsgCloseDeployment{}),
		sdk.MsgTypeURL(&mv1beta5.MsgCloseLease{}),
	}, params.AllowedMsgs)
	require.NoError(t, params.Validate())
}

func TestParamsValidate(t *testing.T) {
	defaults := types.DefaultParams().AllowedMsgs
	require.NotEmpty(t, defaults)

	valid := []struct {
		name string
		msgs []string
	}{
		{name: "default", msgs: defaults},
		{name: "empty list", msgs: []string{}},
		{name: "bank send", msgs: []string{"/cosmos.bank.v1beta1.MsgSend"}},
	}

	for _, tc := range valid {
		t.Run(tc.name, func(t *testing.T) {
			params := types.Params{AllowedMsgs: tc.msgs}
			require.NoError(t, params.Validate())
		})
	}

	withdraw := sdk.MsgTypeURL(&distrtypes.MsgSetWithdrawAddress{})

	// entry is the one the error names.
	invalid := []struct {
		name  string
		msgs  []string
		entry string
	}{
		{name: "empty entry", msgs: []string{""}, entry: ""},
		{name: "no leading slash", msgs: []string{"akash.market.v1beta5.MsgCloseLease"}, entry: "akash.market.v1beta5.MsgCloseLease"},
		{name: "duplicate entry", msgs: append(slices.Clone(defaults), defaults[0]), entry: defaults[0]},
		{name: "set withdraw address", msgs: []string{withdraw}, entry: withdraw},
	}

	for _, tc := range invalid {
		t.Run(tc.name, func(t *testing.T) {
			params := types.Params{AllowedMsgs: tc.msgs}
			err := params.Validate()
			require.ErrorIs(t, err, types.ErrInvalidParam)
			require.ErrorContains(t, err, "allowed_msgs entry "+strconv.Quote(tc.entry))
		})
	}
}
