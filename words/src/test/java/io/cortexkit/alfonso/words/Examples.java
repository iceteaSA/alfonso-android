package io.cortexkit.alfonso.words;

import io.cortexkit.alfonso.bridge.AccountFacts;
import io.cortexkit.alfonso.bridge.AppFacts;
import io.cortexkit.alfonso.bridge.Ask;
import io.cortexkit.alfonso.bridge.BellFacts;
import io.cortexkit.alfonso.bridge.Change;
import io.cortexkit.alfonso.bridge.CheckFor;
import io.cortexkit.alfonso.bridge.ClosedLine;
import io.cortexkit.alfonso.bridge.CommandsFacts;
import io.cortexkit.alfonso.bridge.Content;
import io.cortexkit.alfonso.bridge.DetailsFacts;
import io.cortexkit.alfonso.bridge.DocumentNews;
import io.cortexkit.alfonso.bridge.End;
import io.cortexkit.alfonso.bridge.EventLine;
import io.cortexkit.alfonso.bridge.FonsoFacts;
import io.cortexkit.alfonso.bridge.Given;
import io.cortexkit.alfonso.bridge.HomeFacts;
import io.cortexkit.alfonso.bridge.HomeRow;
import io.cortexkit.alfonso.bridge.LaneRow;
import io.cortexkit.alfonso.bridge.ListChange;
import io.cortexkit.alfonso.bridge.NeedsRow;
import io.cortexkit.alfonso.bridge.NotesNews;
import io.cortexkit.alfonso.bridge.OfFeature;
import io.cortexkit.alfonso.bridge.OpenVersion;
import io.cortexkit.alfonso.bridge.PermissionsFacts;
import io.cortexkit.alfonso.bridge.PictureShows;
import io.cortexkit.alfonso.bridge.Prompt;
import io.cortexkit.alfonso.bridge.RoomLine;
import io.cortexkit.alfonso.bridge.RoomListFacts;
import io.cortexkit.alfonso.bridge.RoomPageFacts;
import io.cortexkit.alfonso.bridge.RoomPageRow;
import io.cortexkit.alfonso.bridge.RoomsFacts;
import io.cortexkit.alfonso.bridge.RowPictures;
import io.cortexkit.alfonso.bridge.SearchNews;
import io.cortexkit.alfonso.bridge.ShareFacts;
import io.cortexkit.alfonso.bridge.StepNews;
import io.cortexkit.alfonso.bridge.TestHooks;
import io.cortexkit.alfonso.bridge.WorkLine;
import io.cortexkit.alfonso.bridge.approval.Check;
import io.cortexkit.alfonso.bridge.bytes.Reader;
import io.cortexkit.alfonso.bridge.features.ContextPage;
import io.cortexkit.alfonso.bridge.features.FoldersPage;
import io.cortexkit.alfonso.bridge.features.MakeupPage;
import io.cortexkit.alfonso.bridge.features.Page;
import io.cortexkit.alfonso.bridge.features.ProfilePage;
import io.cortexkit.alfonso.bridge.features.ProgramsPage;
import io.cortexkit.alfonso.bridge.features.ProjectPage;
import io.cortexkit.alfonso.bridge.features.ReachPage;
import io.cortexkit.alfonso.bridge.features.RunPage;
import io.cortexkit.alfonso.bridge.features.ShellsPage;

import java.util.ArrayList;
import java.util.List;

/**
 * Every value that the core can give, as the tests of bridge/ make them.
 *
 * What makes and reads them is internal to that module, which Kotlin respects also in tests. This file is in Java, because Java
 * doesn't. So bridge/ needs no door that only a test would use.
 */
final class Examples {
    /** Gets each part for which a screen needs words. */
    interface Taker {
        void app(AppFacts facts);
        void home(List<HomeRow> rows, HomeFacts facts);
        void bell(List<NeedsRow> rows, BellFacts facts);
        void fonso(List<NeedsRow> needs, List<LaneRow> lanes, FonsoFacts facts);
        void details(List<WorkLine> work, List<NeedsRow> open, List<ClosedLine> closed, List<EventLine> events, DetailsFacts facts);
        void rooms(List<RoomLine> rooms, RoomListFacts facts, RoomsFacts posts);
        void room(List<RoomPageRow> rows, RoomPageFacts facts);
        void question(io.cortexkit.alfonso.bridge.question.Page page);
        void approval(io.cortexkit.alfonso.bridge.approval.Page page);
        void notes(NotesNews news);
        void version(OpenVersion version);
        void document(DocumentNews news);
        void account(AccountFacts facts);
        void chat(io.cortexkit.alfonso.bridge.chat.Batch batch);
        void picture(PictureShows picture);
        void step(StepNews news);
        void search(SearchNews news);
        void permissions(PermissionsFacts facts);
        void share(ShareFacts facts);
        void end(End end);
        void check(Check check);
        void prompt(Prompt prompt);
        void checkFor(CheckFor check);
        void checkToRun(String title);
        void commands(CommandsFacts facts);
        void makeup(MakeupPage page);
        void shells(ShellsPage page);
        void context(ContextPage page);
        void project(ProjectPage page);
        void profile(ProfilePage page);
        void folders(FoldersPage page);
        void reach(ReachPage page);
        void run(RunPage page);
        void programs(ProgramsPage page);
        void hiring(io.cortexkit.alfonso.bridge.features.HiringPage page);
        void setup(io.cortexkit.alfonso.bridge.features.SetupPage page);
        void recovery(io.cortexkit.alfonso.bridge.features.RecoveryPage page);
        void catalog(io.cortexkit.alfonso.bridge.features.CatalogPage page);
        void connections(io.cortexkit.alfonso.bridge.features.ConnectionsPage page);
        void fields(io.cortexkit.alfonso.bridge.FieldsFacts facts);
        void calls(io.cortexkit.alfonso.bridge.CallsFacts facts);
    }

    private final Reader reader = new Reader();

    /** The same number gives the same examples. The first ones go through every variant of every type. */
    Examples(long seed) {
        TestHooks.INSTANCE.begin(seed);
    }

    void next(Taker taker) {
        var down = reader.next(TestHooks.INSTANCE.example());
        if (down.getFeature() instanceof OfFeature.Page feature) take(feature.getPage(), taker);
        Given given = down.getNext().getGiven();
        if (given instanceof Given.Reply reply) taker.end(reply.getReply().getEnd());
        if (given instanceof Given.Question question) {
            if (question.getQuestion().getAsk() instanceof Ask.Check check) taker.check(check.getCheck());
            if (question.getQuestion().getAsk() instanceof Ask.CheckFor check) taker.checkFor(check.getCheckFor());
            if (question.getQuestion().getAsk() instanceof Ask.CheckToRun check) taker.checkToRun(check.getTitle());
            if (question.getQuestion().getAsk() instanceof Ask.SignApproval sign) taker.prompt(sign.getWhat());
        }
        if (given instanceof Given.Batch batch) take(batch.getBatch().getContent(), taker);
    }

    private static void take(Content content, Taker taker) {
        if (content instanceof Content.App app) {
            taker.app(app.getFacts());
        } else if (content instanceof Content.Home home) {
            taker.home(rows(home.getRows()), home.getFacts());
        } else if (content instanceof Content.Bell bell) {
            taker.bell(rows(bell.getRows()), bell.getFacts());
        } else if (content instanceof Content.Fonso fonso) {
            taker.fonso(rows(fonso.getNews().getNeeds()), rows(fonso.getNews().getLanes()), fonso.getNews().getFacts());
        } else if (content instanceof Content.Details details) {
            var news = details.getNews();
            taker.details(rows(news.getWork()), rows(news.getOpen()), rows(news.getClosed()), rows(news.getTimeline()), news.getFacts());
        } else if (content instanceof Content.Rooms rooms) {
            taker.rooms(rows(rooms.getRooms()), rooms.getFacts(), rooms.getPosts());
        } else if (content instanceof Content.Room room) {
            taker.room(rows(room.getNews().getRows()), room.getNews().getFacts());
        } else if (content instanceof Content.Question question) {
            taker.question(question.getPage());
        } else if (content instanceof Content.Approval approval) {
            taker.approval(approval.getPage());
        } else if (content instanceof Content.Notes notes) {
            taker.notes(notes.getNews());
        } else if (content instanceof Content.Version version) {
            if (version.getPage().getOpen() != null) taker.version(version.getPage().getOpen());
        } else if (content instanceof Content.Document document) {
            taker.document(document.getNews());
        } else if (content instanceof Content.Account account) {
            taker.account(account.getFacts());
        } else if (content instanceof Content.Chat chat) {
            taker.chat(chat.getBatch());
        } else if (content instanceof Content.ChatPictures pictures) {
            for (RowPictures row : pictures.getRows()) row.getPictures().forEach(taker::picture);
        } else if (content instanceof Content.Step step) {
            taker.step(step.getNews());
        } else if (content instanceof Content.Search search) {
            taker.search(search.getNews());
        } else if (content instanceof Content.Permissions permissions) {
            taker.permissions(permissions.getFacts());
        } else if (content instanceof Content.Share share) {
            taker.share(share.getFacts());
        } else if (content instanceof Content.Commands commands) {
            taker.commands(commands.getFacts());
        } else if (content instanceof Content.Fields fields) {
            taker.fields(fields.getFacts());
        } else if (content instanceof Content.Calls calls) {
            taker.calls(calls.getFacts());
        } else if (!(content instanceof Content.Shortcuts || content instanceof Content.Feature || content instanceof Content.ChatFaces
                || content instanceof Content.ChatLinks || content instanceof Content.RoomLinks
                // TODO: these have no words yet. Whoever writes them gives each a function in the Taker.
                || content instanceof Content.Filter || content instanceof Content.Record || content instanceof Content.Storage)) {
            // Android's own shortcuts have a name and a picture, and no words of ours. What is on the page of a feature lies beside it.
            throw new AssertionError("a page that nobody has asked for words for: " + content.getClass());
        }
    }

    /**
     * The sentences of Mail, and those about the versions of all computers, come finished from the core, so the app has no words for them.
     *
     * <p>TODO: nobody has written words for the others yet. Whoever does takes the page out of here and gives it a function in one of the Takers.
     */
    static boolean hasNoWordsYet(Page page) {
        return page instanceof Page.Mail || page instanceof Page.AllComputers || page instanceof Page.Notices || page instanceof Page.Panel
                || page instanceof Page.Threads || page instanceof Page.Artifacts || page instanceof Page.Members || page instanceof Page.Restore;
    }

    private static void take(Page page, Taker taker) {
        if (page instanceof Page.Makeup makeup) {
            taker.makeup(makeup.getMakeupPage());
        } else if (page instanceof Page.Shells shells) {
            taker.shells(shells.getShellsPage());
        } else if (page instanceof Page.Context context) {
            taker.context(context.getContextPage());
        } else if (page instanceof Page.Project project) {
            taker.project(project.getProjectPage());
        } else if (page instanceof Page.Profile profile) {
            taker.profile(profile.getProfilePage());
        } else if (page instanceof Page.Folders folders) {
            taker.folders(folders.getFoldersPage());
        } else if (page instanceof Page.Reach reach) {
            taker.reach(reach.getReachPage());
        } else if (page instanceof Page.Run run) {
            taker.run(run.getRunPage());
        } else if (page instanceof Page.Programs programs) {
            taker.programs(programs.getProgramsPage());
        } else if (page instanceof Page.Hiring hiring) {
            taker.hiring(hiring.getHiringPage());
        } else if (page instanceof Page.Setup setup) {
            taker.setup(setup.getSetupPage());
        } else if (page instanceof Page.Recovery recovery) {
            taker.recovery(recovery.getRecoveryPage());
        } else if (page instanceof Page.Catalog catalog) {
            taker.catalog(catalog.getCatalogPage());
        } else if (page instanceof Page.Connections connections) {
            taker.connections(connections.getConnectionsPage());
        } else if (!(page instanceof Page.Budgets || page instanceof Page.SignIns || page instanceof Page.Secrets
                || page instanceof Page.Verify || page instanceof Page.History || page instanceof Page.Automations || page instanceof Page.ComputerDevices
                || page instanceof Page.Quotas || page instanceof Page.Journey || page instanceof Page.MakeupPreview || page instanceof Page.Worker || hasNoWordsYet(page))) {
            // Those that are named above have their examples in FeatureExamples.
            throw new AssertionError("a page that nobody has asked for words for: " + page.getClass());
        }
    }

    /** All rows that are in a change, wherever they would go. */
    private static <R> List<R> rows(ListChange<? extends R> change) {
        if (change instanceof ListChange.Fresh<? extends R> fresh) return new ArrayList<>(fresh.getRows());
        List<R> rows = new ArrayList<>();
        for (Change<? extends R> step : ((ListChange.Changes<? extends R>) change).getSteps()) {
            if (step instanceof Change.Put<? extends R> put) rows.add(put.getRow());
            if (step instanceof Change.Replace<? extends R> replace) rows.add(replace.getRow());
        }
        return rows;
    }
}
