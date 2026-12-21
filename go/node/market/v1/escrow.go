package v1

import (
	"fmt"
	"strings"

	cerrors "cosmossdk.io/errors"

	ev1 "pkg.akt.dev/go/node/escrow/id/v1"
)

func (id BidID) ToEscrowAccountID() ev1.Account {
	return ev1.Account{
		Scope: ev1.ScopeBid,
		XID:   id.String(),
	}
}

func (id LeaseID) ToEscrowPaymentID() ev1.Payment {
	return ev1.Payment{
		AID: id.DeploymentID().ToEscrowAccountID(),
		XID: fmt.Sprintf("%d/%d/%s", id.GSeq, id.OSeq, id.BidID().providerPath()),
	}
}

func LeaseIDFromPaymentID(id ev1.Payment) (LeaseID, error) {
	if id.AID.Scope != ev1.ScopeDeployment {
		return LeaseID{}, ErrInvalidEscrowID
	}

	account := strings.Split(id.AID.XID, "/")
	payment := strings.Split(id.XID, "/")
	if len(account) != 2 || (len(payment) != 3 && len(payment) != 4) {
		return LeaseID{}, cerrors.Wrapf(ErrInvalidEscrowID, "invalid payment id %s/%s", id.AID.XID, id.XID)
	}

	return ParseLeasePath(append(account, payment...))
}
