// Wait for the DOM to be fully loaded
document.addEventListener('DOMContentLoaded', function() {
    // DOM elements
    const uiCanvas = document.getElementById('ui-canvas');
    const dslCode = document.getElementById('dsl-code');
    const btnListView = document.getElementById('btn-listview');
    const btnContainer = document.getElementById('btn-container');
    const btnText = document.getElementById('btn-text');
    const btnModal = document.getElementById('btn-modal');

    // Initialize the UI - normally this would load the WASM module
    initUI();

    // Event listeners for demo buttons
    btnListView.addEventListener('click', showListViewDemo);
    btnContainer.addEventListener('click', showContainerDemo);
    btnText.addEventListener('click', showTextDemo);
    btnModal.addEventListener('click', showModalDemo);

    // Initialization function - simulating WASM module loading
    function initUI() {
        // In a real implementation, this would initialize the WASM module
        console.log('Initializing UI renderer...');
        
        // For the demo, we'll just remove the loading message after a delay
        setTimeout(() => {
            const loadingElement = uiCanvas.querySelector('.loading');
            if (loadingElement) {
                loadingElement.remove();
            }
            
            // Show the default demo
            showListViewDemo();
        }, 1000);
    }

    // Clear the UI canvas
    function clearCanvas() {
        // Keep only elements that are not demo content
        const children = Array.from(uiCanvas.children);
        children.forEach(child => {
            if (!child.classList.contains('loading')) {
                child.remove();
            }
        });
    }

    // Update the DSL code preview
    function updateDSLCode(code) {
        dslCode.querySelector('code').textContent = code;
    }

    // ListView Demo
    function showListViewDemo() {
        clearCanvas();
        
        // Create a ListView element
        const listView = document.createElement('div');
        listView.className = 'list-view';
        
        // Add list items
        for (let i = 1; i <= 5; i++) {
            const item = document.createElement('div');
            item.className = 'list-item';
            item.textContent = `List Item ${i}`;
            item.addEventListener('click', () => {
                alert(`You clicked on Item ${i}`);
            });
            listView.appendChild(item);
        }
        
        uiCanvas.appendChild(listView);
        
        // Update the DSL code preview
        const listViewDSL = `// ListView Demo DSL Code
let listView = ListView::new()
    .with_height(Dimension::Pixels(300.0))
    .with_width(Dimension::Pixels(500.0))
    .with_item_gap(10.0)
    .scrollable(true);

// Add items to the list
for i in 1..=5 {
    listView.add_item(
        Element::new("text").with_attribute(
            Attribute::String(
                "content".to_string(), 
                format!("List Item {}", i),
                "".to_string()
            )
        )
    );
}

// Convert to Element for rendering
let element: Element = listView.into();`;
        
        updateDSLCode(listViewDSL);
    }

    // Container Demo
    function showContainerDemo() {
        clearCanvas();
        
        // Create a container with multiple elements
        const container = document.createElement('div');
        container.style.padding = '20px';
        container.style.backgroundColor = '#f5f5f5';
        container.style.borderRadius = '4px';
        container.style.border = '1px solid #ddd';
        
        // Header
        const header = document.createElement('h3');
        header.textContent = 'Container Demo';
        header.style.marginBottom = '15px';
        container.appendChild(header);
        
        // Text element
        const text = document.createElement('p');
        text.textContent = 'This is a container with multiple child elements.';
        text.style.marginBottom = '15px';
        container.appendChild(text);
        
        // Button
        const button = document.createElement('button');
        button.textContent = 'Click Me';
        button.addEventListener('click', () => {
            alert('Button clicked!');
        });
        container.appendChild(button);
        
        uiCanvas.appendChild(container);
        
        // Update the DSL code preview
        const containerDSL = `// Container Demo DSL Code
let container = Container::new()
    .with_style(
        StyleProperties::new()
            .with_attr("background-color", Attribute::String(
                "background-color".to_string(), 
                "#f5f5f5".to_string(),
                "".to_string()
            ))
            .with_attr("padding", Attribute::Number(
                "padding".to_string(), 
                20.0,
                "".to_string()
            ))
            .with_attr("border-radius", Attribute::String(
                "border-radius".to_string(), 
                "4px".to_string(),
                "".to_string()
            ))
            .with_attr("border", Attribute::String(
                "border".to_string(), 
                "1px solid #ddd".to_string(),
                "".to_string()
            ))
    );

// Add a header
container.add_child(
    Element::new("text")
        .with_attribute(
            Attribute::String(
                "content".to_string(), 
                "Container Demo".to_string(),
                "".to_string()
            )
        )
        .with_attribute(
            Attribute::String(
                "font-size".to_string(), 
                "18px".to_string(),
                "".to_string()
            )
        )
);

// Add a paragraph
container.add_child(
    Element::new("text")
        .with_attribute(
            Attribute::String(
                "content".to_string(), 
                "This is a container with multiple child elements.".to_string(),
                "".to_string()
            )
        )
);

// Add a button
container.add_child(
    Element::new("button")
        .with_attribute(
            Attribute::String(
                "text".to_string(), 
                "Click Me".to_string(),
                "".to_string()
            )
        )
        .with_event(Event {
            name: "click".to_string(),
            event_id: "button_clicked".to_string(),
            params: HashMap::new(),
        })
);

// Convert to Element for rendering
let element: Element = container.into();`;
        
        updateDSLCode(containerDSL);
    }

    // Text Demo
    function showTextDemo() {
        clearCanvas();
        
        // Create a text showcase with different styles
        const textContainer = document.createElement('div');
        textContainer.style.display = 'flex';
        textContainer.style.flexDirection = 'column';
        textContainer.style.gap = '15px';
        
        // Regular text
        const text1 = document.createElement('p');
        text1.textContent = 'Regular text with default style';
        textContainer.appendChild(text1);
        
        // Styled text - large
        const text2 = document.createElement('p');
        text2.textContent = 'Large heading text with custom color';
        text2.style.fontSize = '24px';
        text2.style.fontWeight = 'bold';
        text2.style.color = '#3498db';
        textContainer.appendChild(text2);
        
        // Styled text - emphasis
        const text3 = document.createElement('p');
        text3.textContent = 'Text with emphasis and different font';
        text3.style.fontStyle = 'italic';
        text3.style.fontFamily = 'Georgia, serif';
        text3.style.color = '#e74c3c';
        textContainer.appendChild(text3);
        
        // Styled text - mono
        const text4 = document.createElement('code');
        text4.textContent = 'Monospaced text for code examples';
        text4.style.fontFamily = 'monospace';
        text4.style.backgroundColor = '#f0f0f0';
        text4.style.padding = '5px 8px';
        text4.style.borderRadius = '4px';
        text4.style.display = 'block';
        textContainer.appendChild(text4);
        
        uiCanvas.appendChild(textContainer);
        
        // Update the DSL code preview
        const textDSL = `// Text Demo DSL Code
// Create a container for the text elements
let container = Container::new();

// Regular text
container.add_child(
    Element::new("text")
        .with_attribute(
            Attribute::String(
                "content".to_string(), 
                "Regular text with default style".to_string(),
                "".to_string()
            )
        )
);

// Large heading text
container.add_child(
    Element::new("text")
        .with_attribute(
            Attribute::String(
                "content".to_string(), 
                "Large heading text with custom color".to_string(),
                "".to_string()
            )
        )
        .with_attribute(
            Attribute::Number(
                "font-size".to_string(), 
                24.0,
                "".to_string()
            )
        )
        .with_attribute(
            Attribute::String(
                "font-weight".to_string(), 
                "bold".to_string(),
                "".to_string()
            )
        )
        .with_attribute(
            Attribute::String(
                "color".to_string(), 
                "#3498db".to_string(),
                "".to_string()
            )
        )
);

// Emphasized text
container.add_child(
    Element::new("text")
        .with_attribute(
            Attribute::String(
                "content".to_string(), 
                "Text with emphasis and different font".to_string(),
                "".to_string()
            )
        )
        .with_attribute(
            Attribute::String(
                "font-style".to_string(), 
                "italic".to_string(),
                "".to_string()
            )
        )
        .with_attribute(
            Attribute::String(
                "font-family".to_string(), 
                "Georgia, serif".to_string(),
                "".to_string()
            )
        )
        .with_attribute(
            Attribute::String(
                "color".to_string(), 
                "#e74c3c".to_string(),
                "".to_string()
            )
        )
);

// Monospaced text
container.add_child(
    Element::new("text")
        .with_attribute(
            Attribute::String(
                "content".to_string(), 
                "Monospaced text for code examples".to_string(),
                "".to_string()
            )
        )
        .with_attribute(
            Attribute::String(
                "font-family".to_string(), 
                "monospace".to_string(),
                "".to_string()
            )
        )
        .with_attribute(
            Attribute::String(
                "background-color".to_string(), 
                "#f0f0f0".to_string(),
                "".to_string()
            )
        )
        .with_attribute(
            Attribute::String(
                "padding".to_string(), 
                "5px 8px".to_string(),
                "".to_string()
            )
        )
        .with_attribute(
            Attribute::String(
                "border-radius".to_string(), 
                "4px".to_string(),
                "".to_string()
            )
        )
);

// Convert to Element for rendering
let element: Element = container.into();`;
        
        updateDSLCode(textDSL);
    }

    // Modal Demo
    function showModalDemo() {
        clearCanvas();
        
        // Create a button to open the modal
        const openButton = document.createElement('button');
        openButton.textContent = 'Open Modal';
        openButton.className = 'open-modal-btn';
        uiCanvas.appendChild(openButton);
        
        // Create modal elements (initially hidden)
        const modalOverlay = document.createElement('div');
        modalOverlay.className = 'modal-overlay';
        modalOverlay.style.display = 'none';
        
        const modalDialog = document.createElement('div');
        modalDialog.className = 'modal-dialog';
        
        const modalHeader = document.createElement('div');
        modalHeader.className = 'modal-header';
        
        const modalTitle = document.createElement('h3');
        modalTitle.textContent = 'Demo Modal';
        
        const closeButton = document.createElement('button');
        closeButton.className = 'close-btn';
        closeButton.textContent = '×';
        
        const modalBody = document.createElement('div');
        modalBody.className = 'modal-body';
        modalBody.innerHTML = `
            <p>This is a modal dialog demonstration.</p>
            <p>Modals are useful for displaying important information or gathering user input without navigating away from the current page.</p>
        `;
        
        const modalFooter = document.createElement('div');
        modalFooter.className = 'modal-footer';
        
        const confirmButton = document.createElement('button');
        confirmButton.textContent = 'Confirm';
        
        const cancelButton = document.createElement('button');
        cancelButton.textContent = 'Cancel';
        cancelButton.style.backgroundColor = '#95a5a6';
        
        // Assemble modal structure
        modalHeader.appendChild(modalTitle);
        modalHeader.appendChild(closeButton);
        
        modalFooter.appendChild(cancelButton);
        modalFooter.appendChild(confirmButton);
        
        modalDialog.appendChild(modalHeader);
        modalDialog.appendChild(modalBody);
        modalDialog.appendChild(modalFooter);
        
        modalOverlay.appendChild(modalDialog);
        uiCanvas.appendChild(modalOverlay);
        
        // Event listeners for modal functionality
        openButton.addEventListener('click', () => {
            modalOverlay.style.display = 'flex';
        });
        
        closeButton.addEventListener('click', () => {
            modalOverlay.style.display = 'none';
        });
        
        confirmButton.addEventListener('click', () => {
            alert('Action confirmed!');
            modalOverlay.style.display = 'none';
        });
        
        cancelButton.addEventListener('click', () => {
            modalOverlay.style.display = 'none';
        });
        
        modalOverlay.addEventListener('click', (e) => {
            if (e.target === modalOverlay) {
                modalOverlay.style.display = 'none';
            }
        });
        
        // Update the DSL code preview
        const modalDSL = `// Modal Demo DSL Code
// Create a button to open the modal
let open_button = Button::new()
    .with_text("Open Modal")
    .with_on_click(Event {
        name: "click".to_string(),
        event_id: "open_modal".to_string(),
        params: HashMap::new(),
    });

// Create a modal dialog
let modal = Modal::new(
    "Demo Modal",  // Title
    vec![          // Content elements
        Element::new("text")
            .with_attribute(
                Attribute::String(
                    "content".to_string(), 
                    "This is a modal dialog demonstration.".to_string(),
                    "".to_string()
                )
            ),
        Element::new("text")
            .with_attribute(
                Attribute::String(
                    "content".to_string(), 
                    "Modals are useful for displaying important information or gathering user input without navigating away from the current page.".to_string(),
                    "".to_string()
                )
            ),
    ]
)
.with_is_open(false)
.with_on_close(Event {
    name: "close".to_string(),
    event_id: "modal_closed".to_string(),
    params: HashMap::new(),
});

// Add footer buttons
modal.add_footer_button(
    Button::new()
        .with_text("Cancel")
        .with_style(
            StyleProperties::new()
                .with_attr("background-color", Attribute::String(
                    "background-color".to_string(), 
                    "#95a5a6".to_string(),
                    "".to_string()
                ))
        )
        .with_on_click(Event {
            name: "click".to_string(),
            event_id: "cancel_clicked".to_string(),
            params: HashMap::new(),
        })
);

modal.add_footer_button(
    Button::new()
        .with_text("Confirm")
        .with_on_click(Event {
            name: "click".to_string(),
            event_id: "confirm_clicked".to_string(),
            params: HashMap::new(),
        })
);

// Container to hold both the button and modal
let container = Container::new();
container.add_child(open_button);
container.add_child(modal);

// Convert to Element for rendering
let element: Element = container.into();`;
        
        updateDSLCode(modalDSL);
    }
}); 