import { LogtoProvider } from "@logto/react";
import { NextUIProvider } from "@nextui-org/react";
import { init } from "@noriginmedia/norigin-spatial-navigation";
import ReactDOM from "react-dom/client";
import { Toaster } from "sonner";

import App from "./App";
import AppContextProvider from "./context";
import { logtoConfig } from "./logto";

init({
  debug: false,
  visualDebug: false,
  shouldFocusDOMNode: true,
  shouldUseNativeEvents: false,
});

// Sentry.init({
//   dsn: "https://f635b27460e474043f2c52267aba576d@o1089884.ingest.us.sentry.io/4507917619494912",
//   integrations: [
//     Sentry.browserTracingIntegration(),
//     Sentry.replayIntegration({
//       maskAllText: false,
//       maskAllInputs: false,
//       blockAllMedia: false,
//     }),
//     Sentry.httpClientIntegration()
//   ],
//   // Tracing
//   tracesSampleRate: 1.0, //  Capture 100% of the transactions
//   // Set 'tracePropagationTargets' to control for which URLs distributed tracing should be enabled
//   tracePropagationTargets: ["localhost", /^https:\/\/yourserver\.io\/api/],
//   // enabled: import.meta.env.PROD && import.meta.env.MODE === "production",
//   environment: import.meta.env.MODE,
//   // Session Replay
//   replaysSessionSampleRate: 0.1, // This sets the sample rate at 10%. You may want to change it to 100% while in development and then sample at a lower rate in production.
//   replaysOnErrorSampleRate: 1.0, // If you're not already sampling the entire session, change the sample rate to 100% when sampling sessions where errors occur.
// });

const root = document.getElementById("root");

if (!root) {
  throw new Error("Root element was not found");
}

ReactDOM.createRoot(root).render(
  <LogtoProvider config={logtoConfig}>
    <NextUIProvider>
      <AppContextProvider>
        <Toaster position="top-center" richColors />
        <App />
      </AppContextProvider>
    </NextUIProvider>
  </LogtoProvider>
);
