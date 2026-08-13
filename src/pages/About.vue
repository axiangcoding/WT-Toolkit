<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { open } from "@tauri-apps/api/shell";

const { t } = useI18n();

const breadcrumbsItems = computed(() => [
  {
    title: t("app.nav_drawer.home"),
    disabled: false,
    href: "/",
  },
  {
    title: t("app.nav_drawer.app_info"),
    disabled: true,
  },
  {
    title: t("app.nav_drawer.about"),
    disabled: true,
    href: "/about",
  },
]);

const sponsorLinks = [
  {
    title: t("about.sponsor.github"),
    url: "https://github.com/sponsors/axiangcoding",
    icon: "mdi-github",
    color: "primary",
  },
  {
    title: t("about.sponsor.coffee"),
    url: "https://www.buymeacoffee.com/axiangcoding",
    icon: "mdi-coffee",
    color: "warning",
  },
];

async function openSponsorLink(url: string) {
  await open(url);
}
</script>

<template>
  <v-breadcrumbs :items="breadcrumbsItems"></v-breadcrumbs>
  <v-container>
    <v-row>
      <v-col cols="12">
        <v-card>
          <v-card-title class="d-flex align-center">
            <v-icon class="mr-2" color="error" icon="mdi-heart" />
            {{ t("about.sponsor.title") }}
          </v-card-title>
          <v-card-text>
            <p class="mb-2">{{ t("about.sponsor.description") }}</p>
            <div class="d-flex flex-wrap ga-2">
              <v-btn
                v-for="(link, index) in sponsorLinks"
                :key="index"
                :color="link.color"
                :prepend-icon="link.icon"
                variant="tonal"
                @click="openSponsorLink(link.url)"
              >
                {{ link.title }}
              </v-btn>
            </div>
          </v-card-text>
        </v-card>
      </v-col>
    </v-row>

    <v-row class="mt-4">
      <v-col cols="12">
        <v-card>
          <v-card-title>{{ t("about.changelog.title") }}</v-card-title>
          <v-card-text>
            <v-timeline side="end">
              <v-timeline-item dot-color="success" fill-dot size="small">
                <v-card color="success" variant="outlined" width="100%">
                  <template v-slot:title>
                    v0.1.1 - {{ t("about.changelog.latest") }}
                  </template>
                  <v-card-subtitle>{{ t("about.changelog.v0_1_1.subtitle") }}</v-card-subtitle>
                  <v-card-text>
                    <div>{{ t("about.changelog.v0_1_1.desc") }}</div>
                  </v-card-text>
                </v-card>
              </v-timeline-item>
              <v-timeline-item dot-color="primary" fill-dot size="small">
                <v-card color="primary" variant="outlined" width="100%">
                  <template v-slot:title>v0.1.0</template>
                  <v-card-subtitle>{{ t("about.changelog.v0_1_0.subtitle") }}</v-card-subtitle>
                  <v-card-text>
                    <div>{{ t("about.changelog.v0_1_0.desc1") }}</div>
                    <div>{{ t("about.changelog.v0_1_0.desc2") }}</div>
                  </v-card-text>
                </v-card>
              </v-timeline-item>
              <v-timeline-item dot-color="secondary" fill-dot size="small">
                <v-card color="secondary" variant="outlined" width="100%">
                  <template v-slot:title>v0.0.6</template>
                  <v-card-subtitle>{{ t("about.changelog.v0_0_6.subtitle") }}</v-card-subtitle>
                  <v-card-text>
                    <div>{{ t("about.changelog.v0_0_6.desc") }}</div>
                  </v-card-text>
                </v-card>
              </v-timeline-item>
            </v-timeline>
          </v-card-text>
        </v-card>
      </v-col>
    </v-row>
  </v-container>
</template>

<style scoped></style>
