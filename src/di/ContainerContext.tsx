import { createContext, useContext, type ReactNode } from "react";
import { container, type Container } from "./container";

const ContainerContext = createContext<Container>(container);

export function ContainerProvider({
  value = container,
  children,
}: {
  value?: Container;
  children: ReactNode;
}) {
  return <ContainerContext.Provider value={value}>{children}</ContainerContext.Provider>;
}

export const useContainer = () => useContext(ContainerContext);
