package v1

import (
	sdkerrors "cosmossdk.io/errors"
	"google.golang.org/grpc/codes"
)

const (
	errInvalidParam uint32 = iota + 1
	errInvalidGenesis
	errPendingWallet
)

var (
	// ErrInvalidParam indicates an invalid chain parameter
	ErrInvalidParam = sdkerrors.RegisterWithGRPCCode(ModuleName, errInvalidParam, codes.InvalidArgument, "parameter invalid")

	// ErrInvalidGenesis indicates an invalid genesis state
	ErrInvalidGenesis = sdkerrors.RegisterWithGRPCCode(ModuleName, errInvalidGenesis, codes.InvalidArgument, "invalid genesis state")

	// ErrPendingWallet indicates an operation a pending wallet may not perform
	ErrPendingWallet = sdkerrors.RegisterWithGRPCCode(ModuleName, errPendingWallet, codes.FailedPrecondition, "wallet is pending hold")
)
