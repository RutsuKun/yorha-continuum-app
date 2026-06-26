import { createContext, useContext } from "react";

import { TAppContext } from "../context";

export const AppContext = createContext<TAppContext | null>(null);

export function useAppContext() {
  const context = useContext(AppContext);

  if (!context) {
    throw new Error("useAppContext must be used inside AppContextProvider");
  }

  return context;
}
