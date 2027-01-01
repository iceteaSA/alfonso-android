package io.cortexkit.alfonso.words;

import io.cortexkit.alfonso.bridge.OfFeature;
import io.cortexkit.alfonso.bridge.TestHooks;
import io.cortexkit.alfonso.bridge.bytes.Reader;
import io.cortexkit.alfonso.bridge.features.AutomationsPage;
import io.cortexkit.alfonso.bridge.features.BudgetsPage;
import io.cortexkit.alfonso.bridge.features.ComputerDevicesPage;
import io.cortexkit.alfonso.bridge.features.HistoryPage;
import io.cortexkit.alfonso.bridge.features.JourneyPage;
import io.cortexkit.alfonso.bridge.features.MakeupPreviewPage;
import io.cortexkit.alfonso.bridge.features.Page;
import io.cortexkit.alfonso.bridge.features.QuotasPage;
import io.cortexkit.alfonso.bridge.features.SecretsPage;
import io.cortexkit.alfonso.bridge.features.SignInsPage;
import io.cortexkit.alfonso.bridge.features.VerifyPage;
import io.cortexkit.alfonso.bridge.features.WorkerPage;

/**
 * Random pages of the features: flows, money, sign-ins and so on. The test build of the Rust library makes them. It's in Java, as
 * {@link Examples} is, because Kotlin doesn't let this module use what is internal to the bridge.
 */
final class FeatureExamples {
    /** Gets each page that {@link Examples} doesn't give. */
    interface Taker {
        void automations(AutomationsPage page);
        void budgets(BudgetsPage page);
        void computerDevices(ComputerDevicesPage page);
        void history(HistoryPage page);
        void journey(JourneyPage page);
        void makeupPreview(MakeupPreviewPage page);
        void quotas(QuotasPage page);
        void secrets(SecretsPage page);
        void signIns(SignInsPage page);
        void verify(VerifyPage page);
        void worker(WorkerPage page);
    }

    private final Reader reader = new Reader();

    /** The same number gives the same examples. */
    FeatureExamples(long seed) {
        TestHooks.INSTANCE.begin(seed);
    }

    void next(Taker taker) {
        Page page = ((OfFeature.Page) reader.next(TestHooks.INSTANCE.featurePage()).getFeature()).getPage();
        if (page instanceof Page.Automations it) {
            taker.automations(it.getAutomationsPage());
        } else if (page instanceof Page.Budgets it) {
            taker.budgets(it.getBudgetsPage());
        } else if (page instanceof Page.ComputerDevices it) {
            taker.computerDevices(it.getComputerDevicesPage());
        } else if (page instanceof Page.History it) {
            taker.history(it.getHistoryPage());
        } else if (page instanceof Page.Journey it) {
            taker.journey(it.getJourneyPage());
        } else if (page instanceof Page.MakeupPreview it) {
            taker.makeupPreview(it.getMakeupPreviewPage());
        } else if (page instanceof Page.Quotas it) {
            taker.quotas(it.getQuotasPage());
        } else if (page instanceof Page.Secrets it) {
            taker.secrets(it.getSecretsPage());
        } else if (page instanceof Page.SignIns it) {
            taker.signIns(it.getSignInsPage());
        } else if (page instanceof Page.Verify it) {
            taker.verify(it.getVerifyPage());
        } else if (page instanceof Page.Worker it) {
            taker.worker(it.getWorkerPage());
        } else if (!(page instanceof Page.Context || page instanceof Page.Folders || page instanceof Page.Makeup || page instanceof Page.Profile
                || page instanceof Page.Programs || page instanceof Page.Project || page instanceof Page.Reach || page instanceof Page.Run
                || page instanceof Page.Shells || page instanceof Page.Hiring || page instanceof Page.Setup || page instanceof Page.Recovery
                || page instanceof Page.Catalog || page instanceof Page.Connections || Examples.hasNoWordsYet(page))) {
            // Those that are named above have a function in the Taker of Examples.
            throw new AssertionError("a page that nobody has asked for words for: " + page.getClass());
        }
    }
}
