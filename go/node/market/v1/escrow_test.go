package v1

import (
	"bytes"
	"math"
	"testing"

	"github.com/stretchr/testify/require"

	sdk "github.com/cosmos/cosmos-sdk/types"

	escrowid "pkg.akt.dev/go/node/escrow/id/v1"
	"pkg.akt.dev/go/node/escrow/module"
)

func TestBidEscrowSequence(t *testing.T) {
	owner := sdk.AccAddress(bytes.Repeat([]byte{1}, 20)).String()
	provider := sdk.AccAddress(bytes.Repeat([]byte{2}, 20)).String()
	base := BidID{
		Owner:    owner,
		DSeq:     10,
		GSeq:     2,
		OSeq:     3,
		Provider: provider,
	}
	legacy := owner + "/10/2/3/" + provider

	for _, tc := range []struct {
		seq    uint32
		suffix string
	}{
		{0, ""},
		{1, "/1"},
		{2, "/2"},
		{math.MaxUint32, "/4294967295"},
	} {
		bid := base
		bid.BSeq = tc.seq
		lease := bid.LeaseID()
		require.Equal(t, tc.seq == 0, bid.Equals(base))
		require.Equal(t, tc.seq == 0, lease.Equals(base.LeaseID()))
		require.Equal(t, "lease/"+legacy+tc.suffix, LeasePath(lease))

		account := bid.ToEscrowAccountID()
		require.Equal(t, "bid/"+legacy+tc.suffix, account.Key())
		gotAccount, err := escrowid.ParseAccount(account.Key())
		require.NoError(t, err)
		require.Equal(t, account, gotAccount)

		payment := lease.ToEscrowPaymentID()
		require.Equal(t, "deployment/"+legacy+tc.suffix, payment.Key())
		gotPayment, err := escrowid.ParsePayment(payment.Key())
		require.NoError(t, err)
		require.Equal(t, payment, gotPayment)
		gotLease, err := LeaseIDFromPaymentID(gotPayment)
		require.NoError(t, err)
		require.Equal(t, lease, gotLease)

		bidPayment := escrowid.Payment{
			AID: account,
			XID: "2/3/" + provider,
		}
		gotPayment, err = escrowid.ParsePayment(bidPayment.Key())
		require.NoError(t, err)
		require.Equal(t, bidPayment, gotPayment)
	}
}

func TestMalformedBidEscrowSequence(t *testing.T) {
	bid := BidID{
		Owner:    sdk.AccAddress(bytes.Repeat([]byte{1}, 20)).String(),
		DSeq:     1,
		GSeq:     1,
		OSeq:     1,
		Provider: sdk.AccAddress(bytes.Repeat([]byte{2}, 20)).String(),
	}
	for _, suffix := range []string{"/", "/0", "/01", "/-1", "/x", "/4294967296", "/1/2"} {
		account := bid.ToEscrowAccountID()
		account.XID += suffix
		_, err := escrowid.ParseAccount(account.Key())
		require.ErrorIs(t, err, module.ErrMalformedKey, suffix)

		payment := bid.LeaseID().ToEscrowPaymentID()
		payment.XID += suffix
		_, err = escrowid.ParsePayment(payment.Key())
		require.ErrorIs(t, err, module.ErrMalformedKey, suffix)
		_, err = LeaseIDFromPaymentID(payment)
		require.Error(t, err, suffix)
	}
}
