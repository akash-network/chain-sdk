package v1

import (
	"errors"
	"fmt"
	"strconv"
	"strings"

	sdk "github.com/cosmos/cosmos-sdk/types"

	dpath "pkg.akt.dev/go/node/deployment/v1beta4"
)

const (
	ordersPath = "orders"
	orderPath  = "order"
	bidsPath   = "bids"
	bidPath    = "bid"
	leasesPath = "leases"
	leasePath  = "lease"
)

var (
	ErrInvalidPath = errors.New("query: invalid path")
	ErrOwnerValue  = errors.New("query: invalid owner value")
	ErrStateValue  = errors.New("query: invalid state value")
)

// LeasePath return lease path of given lease id for queries
func LeasePath(id LeaseID) string {
	return fmt.Sprintf("%s/%s", leasePath, id)
}

// ParseOrderPath returns orderID details with provided queries, and return
// error if occurred due to wrong query
func ParseOrderPath(parts []string) (OrderID, error) {
	if len(parts) < 4 {
		return OrderID{}, ErrInvalidPath
	}

	did, err := dpath.ParseGroupPath(parts[0:3])
	if err != nil {
		return OrderID{}, err
	}

	oseq, err := strconv.ParseUint(parts[3], 10, 32)
	if err != nil {
		return OrderID{}, err
	}

	return MakeOrderID(did, uint32(oseq)), nil
}

// ParseBidPath returns bidID details with provided queries, and return
// error if occurred due to wrong query
func ParseBidPath(parts []string) (BidID, error) {
	if len(parts) != 5 && len(parts) != 6 {
		return BidID{}, ErrInvalidPath
	}

	oid, err := ParseOrderPath(parts[0:4])
	if err != nil {
		return BidID{}, err
	}

	provider, err := sdk.AccAddressFromBech32(parts[4])
	if err != nil {
		return BidID{}, err
	}

	bid := MakeBidID(oid, provider)
	if len(parts) == 6 {
		seq, err := strconv.ParseUint(parts[5], 10, 32)
		if err != nil || strings.HasPrefix(parts[5], "0") {
			return BidID{}, ErrInvalidPath
		}
		bid.BSeq = uint32(seq)
	}
	return bid, nil
}

// ParseLeasePath returns leaseID details with provided queries, and return
// error if occurred due to wrong query
func ParseLeasePath(parts []string) (LeaseID, error) {
	bid, err := ParseBidPath(parts)
	if err != nil {
		return LeaseID{}, err
	}

	return MakeLeaseID(bid), nil
}
