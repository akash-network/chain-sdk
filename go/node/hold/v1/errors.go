package v1

import (
	sdkerrors "cosmossdk.io/errors"
	"google.golang.org/grpc/codes"
)

const (
	errInvalidParam uint32 = iota + 1
	errInvalidGenesis
	errFrozenWallet
)

var (
	// ErrInvalidParam indicates an invalid chain parameter
	ErrInvalidParam = sdkerrors.RegisterWithGRPCCode(ModuleName, errInvalidParam, codes.InvalidArgument, "parameter invalid")

	// ErrInvalidGenesis indicates an invalid genesis state
	ErrInvalidGenesis = sdkerrors.RegisterWithGRPCCode(ModuleName, errInvalidGenesis, codes.InvalidArgument, "invalid genesis state")

	// ErrFrozenWallet indicates an operation a frozen wallet may not perform
	ErrFrozenWallet = sdkerrors.RegisterWithGRPCCode(ModuleName, errFrozenWallet, codes.FailedPrecondition, "wallet is frozen")
)
