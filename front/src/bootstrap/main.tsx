import { createRoot } from "react-dom/client";
import en from "../locales/en.json";
import ptBR from "../locales/pt-BR.json";

const root = document.getElementById("root");
if (!root) throw new Error("Missing application root");
const portuguese = navigator.language.startsWith("pt");
const messages = portuguese ? ptBR : en;
document.documentElement.lang = portuguese ? "pt-BR" : "en";
createRoot(root).render(<h1>{messages.appName}</h1>);
