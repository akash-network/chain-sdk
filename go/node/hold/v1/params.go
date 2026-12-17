package v1

import (
	"strings"
)

// msgSetWithdrawAddressTypeURL may never be allowed: a frozen wallet could
// use it to send its staking rewards to an address that is not held.
const msgSetWithdrawAddressTypeURL = "/cosmos.distribution.v1beta1.MsgSetWithdrawAddress"

// DefaultParams lets a frozen wallet close its deployments and leases. It
// names the deployment v1beta4 and market v1beta5 messages: an upgrade that
// moves those messages to a new version must update hold's allowed_msgs, or
// frozen wallets lose the ability to close.
func DefaultParams() Params {
	return Params{
		AllowedMsgs: []string{
			"/akash.deployment.v1beta4.MsgCloseDeployment",
			"/akash.market.v1beta5.MsgCloseLease",
		},
	}
}

// Validate checks that every allowed message is a type URL starting with "/",
// listed once, and not MsgSetWithdrawAddress.
func (p *Params) Validate() error {
	seen := make(map[string]bool, len(p.AllowedMsgs))
	for _, msg := range p.AllowedMsgs {
		if !strings.HasPrefix(msg, "/") {
			return ErrInvalidParam.Wrapf("allowed_msgs entry %q: must be a type URL starting with \"/\"", msg)
		}

		if msg == msgSetWithdrawAddressTypeURL {
			return ErrInvalidParam.Wrapf("allowed_msgs entry %q: would let a frozen wallet send its rewards past hold", msg)
		}

		if seen[msg] {
			return ErrInvalidParam.Wrapf("allowed_msgs entry %q: listed twice", msg)
		}

		seen[msg] = true
	}

	return nil
}
