import en_us from "./locales/en_us.json";

import { createI18n } from "vue-i18n";

// The interface is English-only. The i18n plumbing is kept so that another
// locale can be added later without touching every component.
const i18n = createI18n({
  legacy: false,
  locale: "en_us",
  fallbackLocale: "en_us",
  messages: {
    en_us,
  },
});

export default i18n;
