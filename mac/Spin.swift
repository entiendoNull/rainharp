import AppKit
import SwiftUI

private let gold = Color(red: 0.99, green: 0.79, blue: 0.44)
private let mint = Color(red: 0.46, green: 0.87, blue: 0.77)

struct Settings: Codable, Equatable {
    var orbit = false
    var yaw = -90, tilt = 12, distance = 440
    var spacing = 0, reaction = 0
    var trail = true
    var strike = 3, hold = 0
    mutating func resetHit() {
        spacing = 0
        reaction = 0
        strike = 3
        hold = 0
        trail = true
    }
    func request(_ key: Int) -> String {
        "\(key) \(yaw) \(tilt) \(orbit ? distance : 0) \(spacing) \(reaction) \(trail ? 1 : 0)"
    }
}

struct Note: Codable, Identifiable {
    var id = UUID()
    let pose: Double
    let gameTick: Int?
    let point: CGPoint?
    let previousBuild: Bool?
    let preview: Settings
    let text: String
}

enum ReviewError: LocalizedError {
    case message(String)
    var errorDescription: String? {
        switch self {
        case .message(let value): return value
        }
    }
}

// One outstanding request. Dragging a control discards stale requests,
// so the most recent pose never waits behind a queue of rendered frames.
final class Renderer {
    private let process = Process()
    private let commands = Pipe(), frames = Pipe()
    private let queue = DispatchQueue(label: "rainharp.spin")
    private let cache = NSCache<NSString, CGImage>()
    private let width = 1152, height = 648

    func launch(_ executable: String, _ complete: @escaping (Result<[Int], Error>) -> Void) {
        process.executableURL = Bundle.main.executableURL!.deletingLastPathComponent().appendingPathComponent(
            executable)
        process.standardOutput = frames
        process.standardInput = commands
        cache.countLimit = 108
        do { try process.run() } catch {
            complete(.failure(error))
            return
        }
        queue.async {
            let result = Result { () throws -> [Int] in
                var line = Data()
                while line.count < 4096 {
                    let byte = try self.read(1)
                    if byte[0] == 10 { break }
                    line.append(byte)
                }
                let values = String(decoding: line, as: UTF8.self).split(separator: " ").compactMap { Int($0) }
                guard values.count > 3, values.dropFirst(2).contains(values[1] * 4) else {
                    throw ReviewError.message(
                        "The replay missed the spin. Rebuild the inspector with the latest encounter.")
                }
                return values
            }
            DispatchQueue.main.async { complete(result) }
        }
    }

    private func read(_ count: Int) throws -> Data {
        var bytes = Data(capacity: count)
        while bytes.count < count {
            guard let next = try frames.fileHandleForReading.read(upToCount: count - bytes.count), !next.isEmpty
            else {
                throw ReviewError.message("The game stopped responding. Reopen Rainharp Spin to retry.")
            }
            bytes.append(next)
        }
        return bytes
    }

    func draw(_ command: String, complete: @escaping (Result<CGImage, Error>) -> Void) {
        if let frame = cache.object(forKey: command as NSString) {
            complete(.success(frame))
            return
        }
        queue.async { [self] in
            let result = Result { () throws -> CGImage in
                try commands.fileHandleForWriting.write(contentsOf: Data((command + "\n").utf8))
                let data = try read(width * height * 4)
                guard let provider = CGDataProvider(data: data as CFData),
                    let image = CGImage(
                        width: width, height: height, bitsPerComponent: 8, bitsPerPixel: 32,
                        bytesPerRow: width * 4, space: CGColorSpace(name: CGColorSpace.sRGB)!,
                        bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.noneSkipLast.rawValue),
                        provider: provider, decode: nil, shouldInterpolate: true, intent: .defaultIntent)
                else {
                    throw ReviewError.message("Could not display this pose. Reopen Rainharp Spin to retry.")
                }
                cache.setObject(image, forKey: command as NSString)
                return image
            }
            DispatchQueue.main.async { complete(result) }
        }
    }
    func stop() { try? commands.fileHandleForWriting.close() }
}

@MainActor final class Studio: ObservableObject {
    @Published var preview = Settings() { didSet { changed() } }
    @Published var original = false { didSet { changed() } }
    @Published var key = 144 {
        didSet {
            if oldValue != key {
                pin = nil
                refresh()
            }
        }
    }
    @Published var rate = 0.5
    @Published var closeLoop = false { didSet { updateSequence() } }
    @Published var image: CGImage?
    @Published var failure = ""
    @Published var saveError = ""
    @Published var playing = false
    @Published var pin: CGPoint?
    @Published var text = ""
    @Published var notes = [Note]()
    private(set) var keys = [Int](), firstTick = 0, hit = 144
    private let renderer = Renderer()
    private var previous: Renderer?
    @Published private(set) var comparing = false
    private var active: Renderer { comparing && original ? previous ?? renderer : renderer }
    private var busy = false
    private var displayedKey = 144
    private var sequence = [Int]()
    private var cursor = 0
    private var timer: Timer?
    private var clock = 0.0, residual = 0.0
    private let url = FileManager.default.homeDirectoryForCurrentUser
        .appendingPathComponent("Movies/Rainharp/Spin notes.json")
    private var writable = true

    var settings: Settings {
        var s = preview
        if original { s.resetHit() }
        return s
    }
    var tick: Int? { keys.firstIndex(of: key).map { firstTick + $0 } }
    var poseLabel: String { String(format: "%.2f", Double(key) / 4) }
    var phase: String {
        switch key {
        case ..<44: return "Windup"
        case 44..<84: return "Load"
        case 84..<108: return "Lead step"
        case 108..<hit: return "Strike"
        case hit: return "Contact"
        case ..<168: return "Follow-through"
        case ..<264: return comparing && original ? "Exit" : "Turn"
        default: return "Recovery"
        }
    }
    func start() {
        if FileManager.default.fileExists(atPath: url.path) {
            do { notes = try JSONDecoder().decode([Note].self, from: Data(contentsOf: url)) } catch {
                saveError = "Could not read Spin notes.json. The file is preserved."
                writable = false
            }
        }
        let reference = Bundle.main.executableURL!.deletingLastPathComponent().appendingPathComponent(
            "previous")
        if FileManager.default.isExecutableFile(atPath: reference.path) {
            previous = Renderer()
        }
        renderer.launch("spin") { [weak self] result in
            guard let self else { return }
            do {
                let info = try result.get()
                firstTick = info[0]
                hit = info[1] * 4
                keys = Array(info.dropFirst(2))
                key = hit
                updateSequence()
                refresh()
                previous?.launch("previous") { [weak self] result in
                    guard let self else { return }
                    // Compare only timelines with matching tick and pose numbers.
                    guard (try? result.get()) == info else {
                        previous?.stop()
                        previous = nil
                        saveError = "Previous timing differs. Comparing edits on this build."
                        return
                    }
                    comparing = true
                    refresh()
                }
            } catch { failure = error.localizedDescription }
        }
    }
    func stop() {
        pause()
        renderer.stop()
        previous?.stop()
    }
    private func changed() {
        pin = nil
        updateSequence()
        refresh()
    }
    private func refresh() {
        guard !busy, !keys.isEmpty, failure.isEmpty else { return }
        busy = true
        let requestedKey = key
        let request = settings.request(key)
        let source = active
        source.draw(request) { [weak self] result in
            guard let self else { return }
            busy = false
            do {
                image = try result.get()
                displayedKey = requestedKey
            } catch {
                failure = error.localizedDescription
                pause()
                return
            }
            if active !== source || settings.request(key) != request { refresh() }
        }
    }
    private func updateSequence() {
        // Replace only the accelerated six-key approach. Preserve the
        // original fractional keys and the opponent's contact elsewhere.
        guard let start = keys.firstIndex(of: hit - 24), let end = keys.firstIndex(of: hit) else { return }
        let count = settings.strike
        let approach = (0..<count).map { hit - 24 + Int((24 * Double($0) / Double(count)).rounded()) }
        sequence =
            Array(keys[..<start]) + approach + Array(repeating: hit, count: settings.hold) + Array(keys[end...])
        if closeLoop { sequence = sequence.filter { $0 >= hit - 32 } }
        cursor = sequence.firstIndex(where: { $0 >= key }) ?? 0
    }
    func pause() {
        playing = false
        timer?.invalidate()
        timer = nil
    }
    func freezeVisiblePose() {
        if playing { jump(displayedKey) }
    }
    func jump(_ value: Int) {
        pause()
        key = min(keys.last ?? 300, max(0, value))
    }
    func step(_ direction: Int, byPose: Bool = false) {
        if byPose {
            jump(direction > 0 ? (key / 4 + 1) * 4 : ((key - 1) / 4) * 4)
        } else {
            jump(direction > 0 ? keys.first(where: { $0 > key }) ?? key : keys.last(where: { $0 < key }) ?? key)
        }
    }
    func toggle() {
        if playing {
            freezeVisiblePose()
            return
        }
        guard !sequence.isEmpty else { return }
        pin = nil
        cursor = sequence.firstIndex(where: { $0 >= key }) ?? 0
        if cursor == sequence.count - 1 { cursor = 0 }
        key = sequence[cursor]
        playing = true
        clock = ProcessInfo.processInfo.systemUptime
        residual = 0
        let timer = Timer(timeInterval: 1 / 120, repeats: true) { [weak self] _ in
            MainActor.assumeIsolated { self?.advance() }
        }
        self.timer = timer
        RunLoop.main.add(timer, forMode: .common)
    }
    private func advance() {
        let now = ProcessInfo.processInfo.systemUptime
        residual += (now - clock) * 60 * rate
        clock = now
        let steps = Int(residual)
        if steps > 0 {
            cursor = (cursor + steps) % sequence.count
            key = sequence[cursor]
            residual -= Double(steps)
        }
    }
    func save(_ changes: [Note]) {
        guard writable else { return }
        do {
            try FileManager.default.createDirectory(
                at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
            let encoder = JSONEncoder()
            encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
            try encoder.encode(changes).write(to: url, options: .atomic)
            notes = changes
            saveError = ""
        } catch { saveError = error.localizedDescription }
    }
    func addNote() {
        freezeVisiblePose()
        let note = Note(
            pose: Double(key) / 4, gameTick: tick, point: pin, previousBuild: comparing && original,
            preview: settings, text: text)
        save(notes + [note])
        if saveError.isEmpty {
            text = ""
            pin = nil
        }
    }
    func recall(_ n: Note) {
        pause()
        original = comparing && n.previousBuild == true
        preview = n.preview
        jump(Int(n.pose * 4))
        pin = n.point
    }
    func copyNotes() {
        let paste = NSPasteboard.general
        paste.clearContents()
        if let data = try? Data(contentsOf: url) {
            paste.setString(String(decoding: data, as: UTF8.self), forType: .string)
        }
    }
}

struct Inspector: View {
    @StateObject private var s = Studio()
    @FocusState private var writing: Bool
    @State private var keyboard: Any?
    @State private var dragStart: Settings?
    @State private var removing: Note?

    var body: some View {
        HStack(spacing: 0) {
            VStack(alignment: .leading, spacing: 14) {
                HStack {
                    Label("SWEEP   /   ASHBOUND", systemImage: "figure.fencing")
                        .font(.headline).tracking(1).foregroundStyle(gold)
                    Spacer()
                    Text(s.phase).foregroundStyle(mint)
                    Text("Pose " + s.poseLabel).monospacedDigit().bold()
                    Text(s.tick.map { "Tick \($0)" } ?? "Between ticks")
                        .foregroundStyle(.secondary).monospacedDigit().frame(width: 98, alignment: .trailing)
                }
                stage
                controls
                HStack {
                    Text("Click to mark a spot  ·  Drag to orbit  ·  ← → step  ·  Shift + ← → move one pose")
                    Spacer()
                    Text("Local preview").foregroundStyle(mint)
                }.foregroundStyle(.secondary).font(.callout)
            }.padding(20)
            Divider()
            ScrollView {
                VStack(alignment: .leading, spacing: 16) {
                    camera
                    Divider()
                    adjustments
                    Divider()
                    feedback
                }.padding(18)
            }.frame(width: 306).background(.white.opacity(0.035))
        }
        .background(Color(red: 0.065, green: 0.082, blue: 0.09))
        .frame(minWidth: 1050, minHeight: 690)
        .preferredColorScheme(.dark)
        .tint(gold)
        .onAppear {
            s.start()
            keyboard = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { event in
                guard NSApp.isActive, !writing, !event.modifierFlags.contains(.command) else { return event }
                switch event.keyCode {
                case 49: s.toggle()
                case 123, 124:
                    s.step(event.keyCode == 123 ? -1 : 1, byPose: event.modifierFlags.contains(.shift))
                case 8: s.jump(s.hit)
                case 0: s.original.toggle()
                default: return event
                }
                return nil
            }
        }
        .onDisappear {
            if let keyboard { NSEvent.removeMonitor(keyboard) }
            s.stop()
        }
        .alert(
            "Remove this note?",
            isPresented: Binding(get: { removing != nil }, set: { if !$0 { removing = nil } })
        ) {
            Button("Remove", role: .destructive) {
                if let id = removing?.id { s.save(s.notes.filter { $0.id != id }) }
            }
            Button("Cancel", role: .cancel) {}
        }
    }

    private var stage: some View {
        Color.black.aspectRatio(16 / 9, contentMode: .fit)
            .overlay {
                if let image = s.image {
                    Image(decorative: image, scale: 1).resizable()
                } else if s.failure.isEmpty {
                    VStack(spacing: 12) {
                        ProgressView()
                        Text("Replaying the fight in Exact…")
                    }
                }
            }
            .overlay {
                GeometryReader { geo in
                    if let p = s.pin {
                        Circle().strokeBorder(gold, lineWidth: 3).background(
                            Circle().fill(.black.opacity(0.12))
                        )
                        .frame(width: 34, height: 34).shadow(radius: 3)
                        .position(x: p.x * geo.size.width, y: p.y * geo.size.height)
                    }
                    Color.clear.contentShape(Rectangle())
                        .gesture(
                            DragGesture(minimumDistance: 0).onChanged { d in
                                s.freezeVisiblePose()
                                if dragStart == nil { dragStart = s.preview }
                                guard let start = dragStart,
                                    abs(d.translation.width) + abs(d.translation.height) > 4
                                else { return }
                                var next = start
                                next.orbit = true
                                next.yaw =
                                    (start.yaw + Int(220 * d.translation.width / geo.size.width) + 540) % 360
                                    - 180
                                next.tilt = min(
                                    85, max(-5, start.tilt + Int(120 * d.translation.height / geo.size.height)))
                                s.preview = next
                            }.onEnded { d in
                                dragStart = nil
                                if abs(d.translation.width) + abs(d.translation.height) <= 4 {
                                    s.pin = CGPoint(
                                        x: d.location.x / geo.size.width, y: d.location.y / geo.size.height)
                                    writing = true
                                }
                            })
                }
            }
            .overlay { if !s.failure.isEmpty { Text(s.failure).padding().background(.black) } }
            .clipShape(RoundedRectangle(cornerRadius: 9))
            .frame(maxWidth: .infinity, maxHeight: .infinity)
    }

    private var controls: some View {
        VStack(spacing: 10) {
            HStack {
                ForEach(
                    [
                        ("Windup", 0), ("Load", 16),
                        ("Lead step", 23), ("Strike", 30),
                        ("Contact", 36),
                        (s.comparing && s.original ? "Exit" : "Turn", 52), ("Recover", 66),
                    ], id: \.1
                ) { title, n in
                    Button(title) { s.jump(n * 4) }.buttonStyle(.plain)
                        .foregroundStyle(n == 36 ? gold : Color.secondary)
                    if n != 66 { Spacer() }
                }
            }
            Slider(
                value: Binding(get: { Double(s.key) }, set: { s.jump(Int($0)) }),
                in: 0...Double(s.keys.last ?? 300), step: 1
            ).accessibilityLabel("Pose")
            HStack(spacing: 10) {
                Button {
                    s.step(-1)
                } label: {
                    Image(systemName: "backward.frame.fill")
                }.help("Previous game tick")
                Button {
                    s.toggle()
                } label: {
                    Label(s.playing ? "Pause" : "Play", systemImage: s.playing ? "pause.fill" : "play.fill")
                        .frame(width: 67)
                }.buttonStyle(.borderedProminent).help("Space")
                Button {
                    s.step(1)
                } label: {
                    Image(systemName: "forward.frame.fill")
                }.help("Next game tick")
                Picker("Playback rate", selection: $s.rate) {
                    Text("¼×").tag(0.25)
                    Text("½×").tag(0.5)
                    Text("1×").tag(1.0)
                }.pickerStyle(.segmented).labelsHidden().frame(width: 146)
                Spacer()
                Toggle("From strike", isOn: $s.closeLoop)
                Button("Go to hit") { s.jump(s.hit) }.help("C")
            }
        }.disabled(s.image == nil)
    }

    private func slider(
        _ label: String, _ path: WritableKeyPath<Settings, Int>, _ range: ClosedRange<Int>, _ suffix: String
    ) -> some View {
        let value = s.preview[keyPath: path]
        return HStack {
            Text(label).frame(width: 82, alignment: .leading)
            Slider(
                value: Binding(
                    get: { Double(s.preview[keyPath: path]) }, set: { s.preview[keyPath: path] = Int($0) }),
                in: Double(range.lowerBound)...Double(range.upperBound), step: 1
            ).accessibilityLabel(label)
            Text("\(value)\(suffix)").monospacedDigit().foregroundStyle(gold).frame(
                width: 55, alignment: .trailing)
        }
    }
    private var camera: some View {
        VStack(alignment: .leading, spacing: 9) {
            Text("Camera").font(.headline)
            HStack {
                Button("Game") { s.preview.orbit = false }
                Button("Side") {
                    s.preview.orbit = true
                    s.preview.yaw = -90
                    s.preview.tilt = 12
                }
                Button("Reverse") {
                    s.preview.orbit = true
                    s.preview.yaw = 90
                    s.preview.tilt = 12
                }
                Button("Top") {
                    s.preview.orbit = true
                    s.preview.yaw = -90
                    s.preview.tilt = 78
                }
            }
            slider("Distance", \.distance, 215...720, " cm").disabled(!s.preview.orbit)
        }
    }
    private var adjustments: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack {
                Text("Try a change").font(.headline)
                Spacer()
                Button("Reset") {
                    s.original = false
                    s.preview = Settings()
                }
            }
            Picker("Compare", selection: $s.original) {
                Text(s.comparing ? "Previous" : "Original").tag(true)
                Text(s.comparing ? "Full turn" : "Preview").tag(false)
            }.labelsHidden().pickerStyle(.segmented).help("Press A to compare in the same view")
            VStack(alignment: .leading, spacing: 9) {
                slider("Strike", \.strike, 1...12, " ticks").help(
                    "Time to cross poses 30–36. The game takes 3 ticks.")
                slider("Hit pause", \.hold, 0...10, " ticks")
                slider("Enemy gap", \.spacing, -45...45, " cm").help(
                    "Move the enemy closer or farther from the hero")
                slider("Reaction", \.reaction, -6...6, " ticks").help(
                    "Negative starts the enemy reaction earlier")
                Toggle("Blade trail", isOn: $s.preview.trail)
            }.disabled(s.original)
            Text("A compares both versions. One tick is 1/60 s. Changes affect this preview only.")
                .font(.callout).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
        }
    }
    private var feedback: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack {
                Text("Notes").font(.headline)
                Spacer()
                if s.pin != nil { Button("Clear mark") { s.pin = nil } }
                if !s.notes.isEmpty { Button("Copy all") { s.copyNotes() } }
            }
            TextField("What looks off?", text: $s.text, axis: .vertical)
                .textFieldStyle(.roundedBorder).lineLimit(2...5).focused($writing)
                .onChange(of: writing) { _, flag in if flag { s.freezeVisiblePose() } }
                .onExitCommand { writing = false }
            Button("Save pose " + s.poseLabel + " and settings") {
                s.addNote()
                writing = false
            }.buttonStyle(.borderedProminent).disabled(s.image == nil).keyboardShortcut(
                .return, modifiers: .command)
            Text(
                s.saveError.isEmpty
                    ? (s.notes.isEmpty ? "Notes stay on this Mac." : "Saved in Movies/Rainharp/Spin notes.json")
                    : s.saveError
            )
            .foregroundStyle(s.saveError.isEmpty ? Color.secondary : Color.red)
            .font(.caption).fixedSize(horizontal: false, vertical: true)
            ForEach(s.notes.reversed()) { n in
                HStack {
                    Button {
                        s.recall(n)
                        writing = false
                    } label: {
                        VStack(alignment: .leading, spacing: 4) {
                            Text("Pose " + String(format: "%.2f", n.pose)).foregroundStyle(mint)
                            Text(n.text.isEmpty ? "Saved settings" : n.text).lineLimit(3)
                                .multilineTextAlignment(.leading)
                        }.frame(maxWidth: .infinity, alignment: .leading)
                    }.buttonStyle(.plain)
                    Button {
                        removing = n
                    } label: {
                        Image(systemName: "trash")
                    }.buttonStyle(.plain)
                }
            }
        }
    }
}

@main struct SpinApp: App {
    var body: some Scene {
        Window("Rainharp   /   Full turn", id: "spin") {
            Inspector()
        }.defaultSize(width: 1270, height: 770)
    }
}
