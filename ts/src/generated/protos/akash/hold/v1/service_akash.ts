import { MsgFreeze, MsgFreezeResponse, MsgUpdateParams, MsgUpdateParamsResponse } from "./msgs.ts";

export const Msg = {
  typeName: "akash.hold.v1.Msg",
  methods: {
    freezeAddress: {
      name: "FreezeAddress",
      input: MsgFreeze,
      output: MsgFreezeResponse,
      get parent() { return Msg; },
    },
    updateParams: {
      name: "UpdateParams",
      input: MsgUpdateParams,
      output: MsgUpdateParamsResponse,
      get parent() { return Msg; },
    },
  },
} as const;
