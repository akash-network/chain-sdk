import { QueryBalanceRequest, QueryBalanceResponse, QueryBalancesRequest, QueryBalancesResponse, QueryParamsRequest, QueryParamsResponse, QueryPendingWalletsRequest, QueryPendingWalletsResponse } from "./query.ts";

export const Query = {
  typeName: "akash.hold.v1.Query",
  methods: {
    params: {
      name: "Params",
      httpPath: "/akash/hold/v1/params",
      input: QueryParamsRequest,
      output: QueryParamsResponse,
      get parent() { return Query; },
    },
    pendingWallets: {
      name: "PendingWallets",
      httpPath: "/akash/hold/v1/pending_wallets",
      input: QueryPendingWalletsRequest,
      output: QueryPendingWalletsResponse,
      get parent() { return Query; },
    },
    balance: {
      name: "Balance",
      httpPath: "/akash/hold/v1/balances/{address}",
      input: QueryBalanceRequest,
      output: QueryBalanceResponse,
      get parent() { return Query; },
    },
    balances: {
      name: "Balances",
      httpPath: "/akash/hold/v1/balances",
      input: QueryBalancesRequest,
      output: QueryBalancesResponse,
      get parent() { return Query; },
    },
  },
} as const;
