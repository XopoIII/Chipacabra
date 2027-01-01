import { For, Show } from "solid-js";
import Star from "lucide-solid/icons/star";
import { t, type TranslationKey } from "../../i18n";
import type {
  PackageCandidate,
  RepoPreview,
  SourceCandidate,
  SourceDialogState,
  SourcePreview,
  UpgradePlanView,
} from "../../types";
import { packageKey, resolveText } from "../../utils";
import { ModalBackdrop } from "./ModalBackdrop";
import { joinMetadata } from "./dialogHelpers";

function confidenceLabel(level: string | null | undefined): string {
  return t(`source.confidence.${level ?? "low"}` as TranslationKey);
}

function SourcePackageList(props: {
  packages: PackageCandidate[];
  selectedPackage: string | null;
  onSelectPackage: (candidate: PackageCandidate) => void;
}) {
  return (
    <Show when={props.packages.length > 0}>
      <div class="meta-heading">{t("source.packageManagers")}</div>
      <div class="candidate-list">
        <For each={props.packages}>
          {(candidate) => (
            <button
              class={`candidate-card${
                props.selectedPackage === packageKey(candidate) ? " selected" : ""
              }`}
              type="button"
              onClick={() => props.onSelectPackage(candidate)}
            >
              <span class="candidate-head">
                <span class="candidate-name">{candidate.name}</span>
                <span class="chip fam-system">{candidate.source}</span>
              </span>
              <span class="candidate-meta mono">
                {candidate.id}
                {candidate.version ? ` · ${candidate.version}` : ""}
              </span>
            </button>
          )}
        </For>
      </div>
    </Show>
  );
}

function SourceCandidateCard(props: {
  candidate: SourceCandidate;
  selected: boolean;
  previewLoading: boolean;
  onSelect: () => void;
}) {
  return (
    <button
      class={`candidate-card${props.selected ? " selected" : ""}`}
      type="button"
      disabled={props.previewLoading}
      onClick={props.onSelect}
    >
      <span class="candidate-head">
        <span class="candidate-name mono">{props.candidate.fullName}</span>
        <span class="candidate-stars">
          <Star class="icon-svg" aria-hidden="true" />
          {props.candidate.stars}
        </span>
      </span>
      <Show when={typeof props.candidate.score === "number"}>
        <span class="candidate-meta">
          {t("source.confidence", {
            level: confidenceLabel(props.candidate.confidenceLevel),
            score: props.candidate.score ?? 0,
          })}
        </span>
      </Show>
      <Show when={props.candidate.description}>
        <span class="candidate-desc">{props.candidate.description}</span>
      </Show>
      <span class="candidate-meta">
        {joinMetadata(
          [
            props.candidate.language,
            props.candidate.pushedAt?.slice(0, 10),
            props.candidate.archived ? t("source.archived") : null,
            props.candidate.fork ? t("source.fork") : null,
          ],
          t("source.noMetadata"),
        )}
      </span>
    </button>
  );
}

function SourceCandidateList(props: {
  candidates: SourceCandidate[];
  selected: string | null;
  previewLoading: boolean;
  onSelectCandidate: (candidate: SourceCandidate) => void;
}) {
  return (
    <Show
      when={props.candidates.length > 0}
      fallback={<p class="settings-line muted">{t("source.noRepos")}</p>}
    >
      <div class="candidate-list">
        <For each={props.candidates}>
          {(candidate) => (
            <SourceCandidateCard
              candidate={candidate}
              selected={props.selected === candidate.fullName}
              previewLoading={props.previewLoading}
              onSelect={() => props.onSelectCandidate(candidate)}
            />
          )}
        </For>
      </div>
    </Show>
  );
}

function SourceSelectedPackage(props: { candidate: PackageCandidate }) {
  return (
    <div class="source-preview">
      <div class="candidate-name mono">{props.candidate.id}</div>
      <div class="candidate-meta">
        {props.candidate.source} · {props.candidate.name}
        {props.candidate.version ? ` · ${props.candidate.version}` : ""}
      </div>
    </div>
  );
}

function SourceConfidenceSource(props: { preview: SourcePreview }) {
  return (
    <div class="candidate-meta">
      {props.preview.confidenceSource === "package"
        ? t("source.confidenceSource.package", { provider: props.preview.provider })
        : props.preview.confidenceSource === "metadata"
          ? t("source.confidenceSource.metadata")
          : props.preview.confidence === null || props.preview.confidence === undefined
            ? t("source.confidenceSource.manual")
            : t("source.confidence", {
                level: confidenceLabel(props.preview.confidenceLevel),
                score: props.preview.confidence ?? 0,
              })}
    </div>
  );
}

function SourceRepoPreview(props: {
  repo: RepoPreview;
  asset: string;
  onAssetChange: (asset: string) => void;
}) {
  return (
    <>
      <div class="candidate-name mono">{props.repo.fullName}</div>
      <Show when={props.repo.description}>
        <p class="settings-line muted">{props.repo.description}</p>
      </Show>
      <div class="candidate-meta">
        {props.repo.latestTag
          ? t("source.latestRelease", {
              tag: props.repo.latestTag ?? "",
              released: props.repo.latestReleased
                ? t("source.latestReleaseDate", {
                    date: props.repo.latestReleased ?? "",
                  })
                : "",
            })
          : t("source.noPublishedRelease")}
      </div>
      <div class="candidate-meta mono">
        {props.repo.selectedAsset
          ? t("source.installer", { asset: props.repo.selectedAsset ?? "" })
          : t("source.noAsset")}
      </div>
      <Show when={props.repo.compatibleAssets.length > 0}>
        <label class="field-label">
          <span>{t("source.installerAsset")}</span>
          <select
            class="text-input"
            value={props.asset}
            onChange={(event) => props.onAssetChange(event.currentTarget.value)}
          >
            <option value="">{t("source.assetAutomatic")}</option>
            <For each={props.repo.compatibleAssets}>
              {(asset) => <option value={asset}>{asset}</option>}
            </For>
          </select>
        </label>
      </Show>
      <Show when={props.repo.warning}>
        {(warning) => <p class="plan-note warn">{warning()}</p>}
      </Show>
    </>
  );
}

function SourceVersionInfo(props: {
  installedVersion?: string | null;
  offeredVersion?: string | null;
}) {
  return (
    <Show when={props.installedVersion || props.offeredVersion}>
      <div class="candidate-meta mono">
        {props.installedVersion
          ? t("source.installedVersion", {
              version: props.installedVersion ?? "",
            })
          : null}
        {props.installedVersion && props.offeredVersion ? " · " : null}
        {props.offeredVersion
          ? t("source.offeredVersion", {
              version: props.offeredVersion ?? "",
            })
          : null}
      </div>
    </Show>
  );
}

function SourcePlanPreview(props: { plan: UpgradePlanView }) {
  return (
    <>
      <div class="meta-heading">{t("source.verificationPlan")}</div>
      <div class="source-preview">
        <div class="candidate-meta">
          {resolveText(props.plan.mechanism, props.plan.mechanism.fallback)}
        </div>
        <Show when={props.plan.command}>
          {(command) => <div class="candidate-meta mono">{command()}</div>}
        </Show>
        <div class="candidate-meta">
          {props.plan.verification.map((item) => resolveText(item, item.fallback)).join(" · ")}
        </div>
        <Show when={props.plan.requiresAdmin}>
          <div class="candidate-meta">{t("source.requiresAdmin")}</div>
        </Show>
      </div>
    </>
  );
}

function SourcePreviewPanel(props: {
  preview: SourcePreview;
  asset: string;
  adding: boolean;
  onAssetChange: (asset: string) => void;
  onRemoveRule: () => void;
}) {
  return (
    <div class="source-preview">
      <Show when={props.preview.existing}>
        <div class="notice">
          <span class="notice-text">
            {t("source.existingRule", {
              provider: props.preview.provider,
              id: props.preview.existingRuleId ?? props.preview.id,
            })}
          </span>
          <button
            class="btn btn-sm"
            type="button"
            disabled={props.adding}
            onClick={props.onRemoveRule}
          >
            {t("source.removeRule")}
          </button>
        </div>
      </Show>
      <SourceConfidenceSource preview={props.preview} />
      <Show when={props.preview.repo}>
        {(repo) => (
          <SourceRepoPreview
            repo={repo()}
            asset={props.asset}
            onAssetChange={props.onAssetChange}
          />
        )}
      </Show>
      <SourceVersionInfo
        installedVersion={props.preview.installedVersion}
        offeredVersion={props.preview.offeredVersion}
      />
      <Show when={props.preview.installedNewerThanOffered}>
        <p class="plan-note warn">
          {t("source.downgradeWarning", {
            installed: props.preview.installedVersion ?? "",
            offered: props.preview.offeredVersion ?? "",
          })}
        </p>
      </Show>
      <SourcePlanPreview plan={props.preview.plan} />
    </div>
  );
}

export function SourceDialog(props: {
  state: SourceDialogState;
  previewLoading: boolean;
  adding: boolean;
  onManualUrlChange: (url: string) => void;
  onPreviewManual: () => void;
  onSelectPackage: (candidate: PackageCandidate) => void;
  onSelectCandidate: (candidate: SourceCandidate) => void;
  onAssetChange: (asset: string) => void;
  onAdd: () => void;
  onRemoveRule: () => void;
  onClose: () => void;
}) {
  const selectedPackage = () =>
    props.state.packages.find((candidate) => packageKey(candidate) === props.state.selectedPackage);

  return (
    <Show when={props.state.open}>
      <ModalBackdrop label={t("source.aria", { name: props.state.name })} onClose={props.onClose}>
        <div class="modal-head">
          <div>
            <div class="modal-title">{t("source.title", { name: props.state.name })}</div>
            <div class="modal-subtitle">{t("source.subtitle")}</div>
          </div>
        </div>

        <div class="modal-body">
          <div class="field-row">
            <input
              class="text-input"
              type="text"
              placeholder={t("source.placeholder")}
              value={props.state.manualUrl}
              onInput={(event) => props.onManualUrlChange(event.currentTarget.value)}
            />
            <button
              class="btn"
              type="button"
              disabled={props.previewLoading}
              onClick={props.onPreviewManual}
            >
              {t("source.checkLink")}
            </button>
          </div>

          <SourcePackageList
            packages={props.state.packages}
            selectedPackage={props.state.selectedPackage}
            onSelectPackage={props.onSelectPackage}
          />

          <div class="meta-heading">{t("source.githubRepos")}</div>
          <SourceCandidateList
            candidates={props.state.candidates}
            selected={props.state.selected}
            previewLoading={props.previewLoading}
            onSelectCandidate={props.onSelectCandidate}
          />

          <Show when={props.previewLoading}>
            <p class="settings-line muted">{t("source.checkingRepo")}</p>
          </Show>

          <Show when={props.state.error}>
            {(err) => (
              <div class="notice error">
                <span class="notice-text">{err()}</span>
              </div>
            )}
          </Show>

          <Show when={selectedPackage()}>
            {(candidate) => <SourceSelectedPackage candidate={candidate()} />}
          </Show>

          <Show when={props.state.preview}>
            {(preview) => (
              <SourcePreviewPanel
                preview={preview()}
                asset={props.state.asset}
                adding={props.adding}
                onAssetChange={props.onAssetChange}
                onRemoveRule={props.onRemoveRule}
              />
            )}
          </Show>
        </div>

        <div class="modal-footer">
          <button class="btn btn-ghost" type="button" onClick={props.onClose}>
            {t("common.cancel")}
          </button>
          <button
            class="btn btn-primary"
            type="button"
            disabled={
              props.adding ||
              props.previewLoading ||
              (!props.state.selectedPackage && !props.state.preview?.repo?.selectedAsset)
            }
            onClick={props.onAdd}
          >
            {props.adding ? t("source.adding") : t("source.add")}
          </button>
        </div>
      </ModalBackdrop>
    </Show>
  );
}
