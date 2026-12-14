# ABOUTME: Task runner for the documentation site. `just site` builds it into site/;
# ABOUTME: `just serve` serves it with live reload. Both run the All Tuner docs kit.

kit := "https://brand.alltuner.com/docs-kit/alltuner-docs-0.4.2.tgz"

site:
    bunx --package {{kit}} alltuner-docs build docs

serve:
    bunx --package {{kit}} alltuner-docs dev docs
