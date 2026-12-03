package v1_test

import (
	"bytes"
	"testing"

	"github.com/cosmos/cosmos-sdk/codec"
	sdk "github.com/cosmos/cosmos-sdk/types"
	sdkerrors "github.com/cosmos/cosmos-sdk/types/errors"
	"github.com/stretchr/testify/require"

	types "pkg.akt.dev/go/node/hold/v1"
	"pkg.akt.dev/go/sdkutil"
)

const malformedAddress = "akash1bad"

func TestMsgFreezeValidateBasic(t *testing.T) {
	require.NoError(t, (&types.MsgFreeze{Address: testAddress(1)}).ValidateBasic())

	invalid := []struct {
		name    string
		address string
	}{
		{name: "empty", address: ""},
		{name: "malformed", address: malformedAddress},
	}

	for _, tc := range invalid {
		t.Run(tc.name, func(t *testing.T) {
			err := (&types.MsgFreeze{Address: tc.address}).ValidateBasic()
			require.ErrorIs(t, err, sdkerrors.ErrInvalidAddress)
		})
	}
}

func TestMsgFreezeSigners(t *testing.T) {
	cdc := sdkutil.NewCodecOptions().NewCodec()
	types.RegisterInterfaces(cdc.InterfaceRegistry())

	a := sdk.AccAddress(bytes.Repeat([]byte{1}, 20))
	msg := &types.MsgFreeze{Address: a.String()}

	signers, _, err := cdc.GetMsgV1Signers(msg)
	require.NoError(t, err)
	require.Equal(t, [][]byte{a}, signers)
	require.Equal(t, []sdk.AccAddress{a}, msg.GetSigners())
}

func TestMsgFreezeRegistered(t *testing.T) {
	ir := sdkutil.NewCodecOptions().NewInterfaceRegistry()
	types.RegisterInterfaces(ir)

	resolved, err := ir.Resolve("/akash.hold.v1.MsgFreeze")
	require.NoError(t, err)
	require.IsType(t, &types.MsgFreeze{}, resolved)

	amino := codec.NewLegacyAmino()
	types.RegisterLegacyAminoCodec(amino)

	encoded, err := amino.MarshalJSON(&types.MsgFreeze{Address: testAddress(1)})
	require.NoError(t, err)
	require.Contains(t, string(encoded), `"type":"akash-sdk/x/hold/MsgFreeze"`)
}
