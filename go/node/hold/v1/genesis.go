package v1

import (
	sdk "github.com/cosmos/cosmos-sdk/types"
)

// DefaultGenesisState returns default params with no pending wallets and no
// held balances.
func DefaultGenesisState() *GenesisState {
	return &GenesisState{
		Params:         DefaultParams(),
		PendingWallets: []string{},
		Balances:       []Balance{},
	}
}

// Validate checks that every address is valid and listed once, comparing
// decoded bytes so case variants of one address collide, and that every
// balance holds a valid, non-empty set of coins.
func (g *GenesisState) Validate() error {
	if err := g.Params.Validate(); err != nil {
		return ErrInvalidGenesis.Wrapf("params: %s", err)
	}

	wallets := make(map[string]bool, len(g.PendingWallets))
	for _, wallet := range g.PendingWallets {
		addr, err := sdk.AccAddressFromBech32(wallet)
		if err != nil {
			return ErrInvalidGenesis.Wrapf("pending wallet %q: %s", wallet, err)
		}

		if wallets[string(addr)] {
			return ErrInvalidGenesis.Wrapf("duplicate pending wallet %s", wallet)
		}

		wallets[string(addr)] = true
	}

	held := make(map[string]bool, len(g.Balances))
	for _, balance := range g.Balances {
		addr, err := sdk.AccAddressFromBech32(balance.Address)
		if err != nil {
			return ErrInvalidGenesis.Wrapf("balance address %q: %s", balance.Address, err)
		}

		if held[string(addr)] {
			return ErrInvalidGenesis.Wrapf("duplicate balance for %s", balance.Address)
		}

		held[string(addr)] = true

		if balance.Coins.Empty() || balance.Coins.IsAnyNil() {
			return ErrInvalidGenesis.Wrapf("empty balance for %s", balance.Address)
		}

		if err := balance.Coins.Validate(); err != nil {
			return ErrInvalidGenesis.Wrapf("balance for %s: %s", balance.Address, err)
		}
	}

	return nil
}
