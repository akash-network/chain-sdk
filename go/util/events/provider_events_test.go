package events

import (
	"testing"
	"time"

	abci "github.com/cometbft/cometbft/abci/types"
	sdk "github.com/cosmos/cosmos-sdk/types"
	"github.com/cosmos/gogoproto/proto"
	"github.com/stretchr/testify/require"

	atypes "pkg.akt.dev/go/node/audit/v1"
	ptypes "pkg.akt.dev/go/node/provider/v1beta4"
)

func TestEventsPublishProviderAttributeChanges(t *testing.T) {
	want := []proto.Message{
		&ptypes.EventProviderUpdated{Owner: "provider"},
		&atypes.EventTrustedAuditorCreated{
			Owner:   "provider",
			Auditor: "auditor",
		},
		&atypes.EventTrustedAuditorDeleted{
			Owner:   "provider",
			Auditor: "auditor",
		},
	}
	var raw []abci.Event
	for _, msg := range want {
		ev, err := sdk.TypedEventToEvent(msg)
		require.NoError(t, err)
		raw = append(raw, abci.Event(ev))
	}

	node := newFakeNode()
	sub := newTestService(t, node, tuning{
		watchdog:         time.Hour,
		retryInterval:    5 * time.Millisecond,
		prunedCheckAfter: 50 * time.Millisecond,
	})
	node.set(func(f *fakeNode) {
		f.blocks[101] = txBlock(101, raw...)
	})
	node.pushHeader(101)

	for _, msg := range want {
		select {
		case got := <-sub.Events():
			require.IsType(t, msg, got, "consumers require typed event pointers")
			require.Equal(t, msg, got)
		case <-time.After(time.Second):
			t.Fatalf("did not publish %T", msg)
		}
	}
	requireNoMoreEvents(t, sub, 20*time.Millisecond)
}
