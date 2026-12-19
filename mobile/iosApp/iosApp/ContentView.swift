import SwiftUI
import UIKit
import Shared

struct ComposeView: UIViewControllerRepresentable {
    private let secretStore = IosSecretStore()

    func makeUIViewController(context: Context) -> UIViewController {
        MainViewControllerKt.MainViewController(secretStore: secretStore)
    }

    func updateUIViewController(_ uiViewController: UIViewController, context: Context) {}
}

struct ContentView: View {
    var body: some View {
        ComposeView()
            .ignoresSafeArea(.keyboard)
    }
}
