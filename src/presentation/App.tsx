import { ContainerProvider } from "@/di/ContainerContext";
import { HomePage } from "@/presentation/pages/HomePage";
import "@/presentation/styles/global.css";

export default function App() {
  return (
    <ContainerProvider>
      <HomePage />
    </ContainerProvider>
  );
}
