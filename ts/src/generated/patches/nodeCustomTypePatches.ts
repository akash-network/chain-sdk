import { Int, bigIntFromJSON, bigIntFromPartial } from "../../encoding/customTypes/Int.ts";
import { encodeBinary, decodeBinary } from "../../encoding/binaryEncoding.ts";
import type * as _protos_akash_base_resources_v1beta4_resourcevalue from "../protos/akash/base/resources/v1beta4/resourcevalue.ts";
import { LegacyDec } from "../../encoding/customTypes/LegacyDec.ts";
import type * as _protos_akash_bme_v1_types from "../protos/akash/bme/v1/types.ts";
import type * as _protos_akash_bme_v1_events from "../protos/akash/bme/v1/events.ts";
import type * as _protos_akash_bme_v1_query from "../protos/akash/bme/v1/query.ts";
import type * as _protos_cosmos_base_v1beta1_coin from "../protos/cosmos/base/v1beta1/coin.ts";
import type * as _protos_akash_escrow_types_v1_balance from "../protos/akash/escrow/types/v1/balance.ts";
import type * as _protos_akash_oracle_v1_prices from "../protos/akash/oracle/v1/prices.ts";
import type * as _protos_akash_oracle_v2_prices from "../protos/akash/oracle/v2/prices.ts";
import type * as _protos_akash_oracle_v2_events from "../protos/akash/oracle/v2/events.ts";
import type * as _protos_akash_oracle_v2_msgs from "../protos/akash/oracle/v2/msgs.ts";
import type * as _protos_akash_sink_v1_types from "../protos/akash/sink/v1/types.ts";
import type * as _protos_akash_sink_v1_params from "../protos/akash/sink/v1/params.ts";
import type * as _protos_akash_verification_v1_msg from "../protos/akash/verification/v1/msg.ts";

const p = {
  "akash.base.resources.v1beta4.ResourceValue": Object.assign(function(value: any, transformType: 'encode' | 'decode') {
    if (value == null) return;
    const newValue = { ...value };
    if (value.val != null) newValue.val = transformType === 'encode' ? encodeBinary(Int.encode(value.val)) : Int.decode(decodeBinary(value.val));
    return newValue;
  }, {
    fromJSON(object: any) {
      const newValue: any = {};
      newValue.val = bigIntFromJSON(object.val);
      return newValue;
    },
    toJSON(value: any) {
      const newValue: any = {};
      if (value.val != null) newValue.val = value.val.toString();
      return newValue;
    },
    fromPartial(newValue: any) {
      if (newValue.val != null) newValue.val = bigIntFromPartial(newValue.val);
      return newValue;
    },
  }),
  "akash.bme.v1.CollateralRatio"(value: _protos_akash_bme_v1_types.CollateralRatio | undefined | null, transformType: 'encode' | 'decode') {
    if (value == null) return;
    const newValue = { ...value };
    if (value.ratio != null) newValue.ratio = LegacyDec[transformType](value.ratio);
    if (value.referencePrice != null) newValue.referencePrice = LegacyDec[transformType](value.referencePrice);
    return newValue;
  },
  "akash.bme.v1.CoinPrice"(value: _protos_akash_bme_v1_types.CoinPrice | undefined | null, transformType: 'encode' | 'decode') {
    if (value == null) return;
    const newValue = { ...value };
    if (value.price != null) newValue.price = LegacyDec[transformType](value.price);
    return newValue;
  },
  "akash.bme.v1.EventMintStatusChange"(value: _protos_akash_bme_v1_events.EventMintStatusChange | undefined | null, transformType: 'encode' | 'decode') {
    if (value == null) return;
    const newValue = { ...value };
    if (value.collateralRatio != null) newValue.collateralRatio = LegacyDec[transformType](value.collateralRatio);
    return newValue;
  },
  "akash.bme.v1.QueryStatusResponse"(value: _protos_akash_bme_v1_query.QueryStatusResponse | undefined | null, transformType: 'encode' | 'decode') {
    if (value == null) return;
    const newValue = { ...value };
    if (value.collateralRatio != null) newValue.collateralRatio = LegacyDec[transformType](value.collateralRatio);
    if (value.warnThreshold != null) newValue.warnThreshold = LegacyDec[transformType](value.warnThreshold);
    if (value.haltThreshold != null) newValue.haltThreshold = LegacyDec[transformType](value.haltThreshold);
    return newValue;
  },
  "cosmos.base.v1beta1.DecCoin"(value: _protos_cosmos_base_v1beta1_coin.DecCoin | undefined | null, transformType: 'encode' | 'decode') {
    if (value == null) return;
    const newValue = { ...value };
    if (value.amount != null) newValue.amount = LegacyDec[transformType](value.amount);
    return newValue;
  },
  "akash.escrow.types.v1.Balance"(value: _protos_akash_escrow_types_v1_balance.Balance | undefined | null, transformType: 'encode' | 'decode') {
    if (value == null) return;
    const newValue = { ...value };
    if (value.amount != null) newValue.amount = LegacyDec[transformType](value.amount);
    return newValue;
  },
  "akash.oracle.v1.PriceDataState"(value: _protos_akash_oracle_v1_prices.PriceDataState | undefined | null, transformType: 'encode' | 'decode') {
    if (value == null) return;
    const newValue = { ...value };
    if (value.price != null) newValue.price = LegacyDec[transformType](value.price);
    return newValue;
  },
  "akash.oracle.v1.AggregatedPrice"(value: _protos_akash_oracle_v1_prices.AggregatedPrice | undefined | null, transformType: 'encode' | 'decode') {
    if (value == null) return;
    const newValue = { ...value };
    if (value.twap != null) newValue.twap = LegacyDec[transformType](value.twap);
    if (value.medianPrice != null) newValue.medianPrice = LegacyDec[transformType](value.medianPrice);
    if (value.minPrice != null) newValue.minPrice = LegacyDec[transformType](value.minPrice);
    if (value.maxPrice != null) newValue.maxPrice = LegacyDec[transformType](value.maxPrice);
    return newValue;
  },
  "akash.oracle.v2.PriceDataState"(value: _protos_akash_oracle_v2_prices.PriceDataState | undefined | null, transformType: 'encode' | 'decode') {
    if (value == null) return;
    const newValue = { ...value };
    if (value.price != null) newValue.price = LegacyDec[transformType](value.price);
    return newValue;
  },
  "akash.oracle.v2.AggregatedPrice"(value: _protos_akash_oracle_v2_prices.AggregatedPrice | undefined | null, transformType: 'encode' | 'decode') {
    if (value == null) return;
    const newValue = { ...value };
    if (value.twap != null) newValue.twap = LegacyDec[transformType](value.twap);
    if (value.medianPrice != null) newValue.medianPrice = LegacyDec[transformType](value.medianPrice);
    if (value.minPrice != null) newValue.minPrice = LegacyDec[transformType](value.minPrice);
    if (value.maxPrice != null) newValue.maxPrice = LegacyDec[transformType](value.maxPrice);
    return newValue;
  },
  "akash.oracle.v2.EventPriceData"(value: _protos_akash_oracle_v2_events.EventPriceData | undefined | null, transformType: 'encode' | 'decode') {
    if (value == null) return;
    const newValue = { ...value };
    if (value.price != null) newValue.price = LegacyDec[transformType](value.price);
    return newValue;
  },
  "akash.oracle.v2.MsgAddPriceEntry"(value: _protos_akash_oracle_v2_msgs.MsgAddPriceEntry | undefined | null, transformType: 'encode' | 'decode') {
    if (value == null) return;
    const newValue = { ...value };
    if (value.price != null) newValue.price = LegacyDec[transformType](value.price);
    return newValue;
  },
  "akash.sink.v1.ReporterPolicy"(value: _protos_akash_sink_v1_types.ReporterPolicy | undefined | null, transformType: 'encode' | 'decode') {
    if (value == null) return;
    const newValue = { ...value };
    if (value.threshold != null) newValue.threshold = LegacyDec[transformType](value.threshold);
    return newValue;
  },
  "akash.sink.v1.Params"(value: _protos_akash_sink_v1_params.Params | undefined | null, transformType: 'encode' | 'decode') {
    if (value == null) return;
    const newValue = { ...value };
    if (value.reportersThreshold != null) newValue.reportersThreshold = LegacyDec[transformType](value.reportersThreshold);
    return newValue;
  },
  "akash.verification.v1.MsgSlashProviderBond"(value: _protos_akash_verification_v1_msg.MsgSlashProviderBond | undefined | null, transformType: 'encode' | 'decode') {
    if (value == null) return;
    const newValue = { ...value };
    if (value.slashFraction != null) newValue.slashFraction = LegacyDec[transformType](value.slashFraction);
    return newValue;
  }
};

export const patches = p;

export const typeOverrides = {
  "akash.base.resources.v1beta4.ResourceValue": {
    "val": "bigint"
  }
} as const;
