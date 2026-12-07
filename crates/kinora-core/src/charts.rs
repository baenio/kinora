use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::id::PersonId;
use crate::project::Project;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChartKind {
    Pedigree,
    Descendants,
    Hourglass,
    Fan,
}

impl ChartKind {
    pub const ALL: [ChartKind; 4] = [
        ChartKind::Pedigree,
        ChartKind::Descendants,
        ChartKind::Hourglass,
        ChartKind::Fan,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Pedigree => "Pedigree",
            Self::Descendants => "Descendants",
            Self::Hourglass => "Hourglass",
            Self::Fan => "Fan",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Pedigree => "Direct ancestors, generation by generation",
            Self::Descendants => "Every descendant of the chosen person",
            Self::Hourglass => "Ancestors above, descendants below",
            Self::Fan => "A radial ancestor fan",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChartOptions {
    pub root: Option<PersonId>,
    pub depth: u8,
}

impl Default for ChartOptions {
    fn default() -> Self {
        Self {
            root: None,
            depth: 4,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeKind {
    ParentChild,
    Partner,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChartNode {
    pub person: PersonId,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    /// 0 is the root; negative is ancestors, positive descendants.
    pub generation: i32,
    pub is_root: bool,
    pub partner: Option<PersonId>,
    /// Fan charts: start and end angle of the wedge in radians.
    pub angle: Option<(f32, f32)>,
    /// Fan charts: inner and outer radius of the wedge.
    pub radius: Option<(f32, f32)>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChartEdge {
    pub from: PersonId,
    pub to: PersonId,
    pub kind: EdgeKind,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChartLayout {
    pub nodes: Vec<ChartNode>,
    pub edges: Vec<ChartEdge>,
    pub width: f32,
    pub height: f32,
    pub root: Option<PersonId>,
}

const NODE_W: f32 = 188.0;
const NODE_H: f32 = 60.0;
const H_GAP: f32 = 46.0;
const V_GAP: f32 = 26.0;
const PAD: f32 = 36.0;

#[derive(Clone, Debug)]
struct TreeNode {
    id: PersonId,
    children: Vec<TreeNode>,
}

impl ChartLayout {
    pub fn build(project: &Project, kind: ChartKind, options: &ChartOptions) -> Self {
        let root = options
            .root
            .clone()
            .or_else(|| project.home_person().map(|p| p.id.clone()))
            .filter(|id| project.people.contains_key(id));
        let Some(root) = root else {
            return Self::default();
        };
        let depth = options.depth.clamp(1, 10);
        let mut layout = match kind {
            ChartKind::Pedigree => pedigree(project, &root, depth),
            ChartKind::Descendants => descendants(project, &root, depth),
            ChartKind::Hourglass => hourglass(project, &root, depth),
            ChartKind::Fan => fan(project, &root, depth.min(6)),
        };
        layout.root = Some(root);
        layout.finish();
        layout
    }

    fn finish(&mut self) {
        if self.nodes.is_empty() {
            return;
        }
        let min_x = self.nodes.iter().map(|n| n.x).fold(f32::INFINITY, f32::min);
        let min_y = self.nodes.iter().map(|n| n.y).fold(f32::INFINITY, f32::min);
        let max_x = self
            .nodes
            .iter()
            .map(|n| n.x + n.w)
            .fold(f32::NEG_INFINITY, f32::max);
        let max_y = self
            .nodes
            .iter()
            .map(|n| n.y + n.h)
            .fold(f32::NEG_INFINITY, f32::max);
        let dx = PAD - min_x;
        let dy = PAD - min_y;
        for node in &mut self.nodes {
            node.x += dx;
            node.y += dy;
        }
        self.width = (max_x - min_x) + PAD * 2.0;
        self.height = (max_y - min_y) + PAD * 2.0;
        self.dedupe();
    }

    fn dedupe(&mut self) {
        let mut seen = HashSet::new();
        self.nodes.retain(|node| seen.insert(node.person.clone()));
        let mut seen_edges = HashSet::new();
        self.edges.retain(|edge| {
            seen_edges.insert((
                edge.from.clone(),
                edge.to.clone(),
                match edge.kind {
                    EdgeKind::ParentChild => 0,
                    EdgeKind::Partner => 1,
                },
            ))
        });
    }

    pub fn node(&self, person: &str) -> Option<&ChartNode> {
        self.nodes.iter().find(|n| n.person == person)
    }

    pub fn generation(&self, generation: i32) -> impl Iterator<Item = &ChartNode> {
        self.nodes
            .iter()
            .filter(move |n| n.generation == generation)
    }
}

fn build_up(project: &Project, root: &str, depth: u8) -> TreeNode {
    fn build(project: &Project, id: &str, depth: u8, path: &mut HashSet<String>) -> TreeNode {
        let mut node = TreeNode {
            id: id.to_string(),
            children: Vec::new(),
        };
        if depth == 0 || !path.insert(id.to_string()) {
            return node;
        }
        let mut parents = project.parents(id);
        // Put the father/male parent first for a conventional chart.
        parents.sort_by_key(|p| {
            let sex = project.person(p).map(|p| p.sex).unwrap_or_default();
            match sex {
                crate::person::Sex::Male => 0,
                crate::person::Sex::Female => 1,
                _ => 2,
            }
        });
        for parent in parents.into_iter().take(2) {
            node.children.push(build(project, &parent, depth - 1, path));
        }
        path.remove(id);
        node
    }
    build(project, root, depth, &mut HashSet::new())
}

fn build_down(project: &Project, root: &str, depth: u8) -> TreeNode {
    fn build(project: &Project, id: &str, depth: u8, path: &mut HashSet<String>) -> TreeNode {
        let mut node = TreeNode {
            id: id.to_string(),
            children: Vec::new(),
        };
        if depth == 0 || !path.insert(id.to_string()) {
            return node;
        }
        let mut children = project.children(id);
        children.sort_by_key(|c| project.person(c).map(|p| p.sort_key()).unwrap_or_default());
        for child in children {
            node.children.push(build(project, &child, depth - 1, path));
        }
        path.remove(id);
        node
    }
    build(project, root, depth, &mut HashSet::new())
}

fn measure_v(node: &TreeNode) -> f32 {
    if node.children.is_empty() {
        return NODE_W;
    }
    let children: f32 = node.children.iter().map(measure_v).sum::<f32>()
        + H_GAP * (node.children.len().saturating_sub(1) as f32);
    children.max(NODE_W)
}

#[allow(clippy::too_many_arguments)]
fn place_v(
    project: &Project,
    node: &TreeNode,
    left: f32,
    level: i32,
    direction: i32,
    partner: bool,
    nodes: &mut Vec<ChartNode>,
    edges: &mut Vec<ChartEdge>,
) -> f32 {
    let span = measure_v(node);
    let center_x = left + span / 2.0;
    let center_y = direction as f32 * level as f32 * (NODE_H + V_GAP);
    let partner_id = if partner {
        project
            .partners(&node.id)
            .into_iter()
            .next()
            .filter(|p| !node.children.iter().any(|c| &c.id == p))
    } else {
        None
    };
    nodes.push(ChartNode {
        person: node.id.clone(),
        x: center_x - NODE_W / 2.0,
        y: center_y - NODE_H / 2.0,
        w: NODE_W,
        h: NODE_H,
        generation: direction * level,
        is_root: level == 0,
        partner: partner_id,
        angle: None,
        radius: None,
    });
    if !node.children.is_empty() {
        let children_span: f32 = node.children.iter().map(measure_v).sum::<f32>()
            + H_GAP * (node.children.len().saturating_sub(1) as f32);
        let mut child_left = left + (span - children_span) / 2.0;
        for child in &node.children {
            let child_span = measure_v(child);
            place_v(
                project,
                child,
                child_left,
                level + 1,
                direction,
                partner,
                nodes,
                edges,
            );
            edges.push(ChartEdge {
                from: child.id.clone(),
                to: node.id.clone(),
                kind: EdgeKind::ParentChild,
            });
            child_left += child_span + H_GAP;
        }
    }
    center_x
}

fn descendants(project: &Project, root: &str, depth: u8) -> ChartLayout {
    let tree = build_down(project, root, depth);
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    place_v(project, &tree, 0.0, 0, 1, true, &mut nodes, &mut edges);
    ChartLayout {
        nodes,
        edges,
        ..ChartLayout::default()
    }
}

fn hourglass(project: &Project, root: &str, depth: u8) -> ChartLayout {
    let up = build_up(project, root, depth);
    let down = build_down(project, root, depth);
    let mut nodes = Vec::new();
    let mut edges = Vec::new();

    // Ancestors: negative Y, root at the bottom of the upper half.
    place_v(project, &up, 0.0, 0, -1, false, &mut nodes, &mut edges);
    let up_root_x = nodes
        .iter()
        .find(|n| n.person == root)
        .map(|n| n.x + n.w / 2.0)
        .unwrap_or(0.0);

    // Descendants: positive Y, shifted so the two roots line up.
    let mut down_nodes = Vec::new();
    let mut down_edges = Vec::new();
    place_v(
        project,
        &down,
        0.0,
        0,
        1,
        true,
        &mut down_nodes,
        &mut down_edges,
    );
    let down_root_x = down_nodes
        .iter()
        .find(|n| n.person == root)
        .map(|n| n.x + n.w / 2.0)
        .unwrap_or(0.0);
    let dx = up_root_x - down_root_x;
    for node in &mut down_nodes {
        node.x += dx;
    }
    for node in down_nodes {
        if !nodes.iter().any(|n| n.person == node.person) {
            nodes.push(node);
        }
    }
    edges.extend(down_edges);

    ChartLayout {
        nodes,
        edges,
        ..ChartLayout::default()
    }
}

fn measure_h(node: &TreeNode) -> f32 {
    if node.children.is_empty() {
        return NODE_H;
    }
    let children: f32 = node.children.iter().map(measure_h).sum::<f32>()
        + V_GAP * (node.children.len().saturating_sub(1) as f32);
    children.max(NODE_H)
}

fn place_h(
    node: &TreeNode,
    top: f32,
    level: i32,
    nodes: &mut Vec<ChartNode>,
    edges: &mut Vec<ChartEdge>,
) -> f32 {
    let span = measure_h(node);
    let center_y = top + span / 2.0;
    nodes.push(ChartNode {
        person: node.id.clone(),
        x: level as f32 * (NODE_W + H_GAP),
        y: center_y - NODE_H / 2.0,
        w: NODE_W,
        h: NODE_H,
        generation: level,
        is_root: level == 0,
        partner: None,
        angle: None,
        radius: None,
    });
    if !node.children.is_empty() {
        let children_span: f32 = node.children.iter().map(measure_h).sum::<f32>()
            + V_GAP * (node.children.len().saturating_sub(1) as f32);
        let mut child_top = top + (span - children_span) / 2.0;
        for child in &node.children {
            let child_span = measure_h(child);
            place_h(child, child_top, level + 1, nodes, edges);
            edges.push(ChartEdge {
                from: child.id.clone(),
                to: node.id.clone(),
                kind: EdgeKind::ParentChild,
            });
            child_top += child_span + V_GAP;
        }
    }
    center_y
}

fn pedigree(project: &Project, root: &str, depth: u8) -> ChartLayout {
    let tree = build_up(project, root, depth);
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    place_h(&tree, 0.0, 0, &mut nodes, &mut edges);
    ChartLayout {
        nodes,
        edges,
        ..ChartLayout::default()
    }
}

fn fan(project: &Project, root: &str, depth: u8) -> ChartLayout {
    let tree = build_up(project, root, depth);
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    let ring_gap = 108.0;
    let max_radius = depth as f32 * ring_gap;

    nodes.push(ChartNode {
        person: tree.id.clone(),
        x: -70.0,
        y: -32.0,
        w: 140.0,
        h: 64.0,
        generation: 0,
        is_root: true,
        partner: None,
        angle: None,
        radius: None,
    });

    fn walk(
        node: &TreeNode,
        generation: u8,
        start: f32,
        end: f32,
        ring_gap: f32,
        nodes: &mut Vec<ChartNode>,
        edges: &mut Vec<ChartEdge>,
    ) {
        let count = node.children.len().max(1);
        let step = (end - start) / count as f32;
        for (index, child) in node.children.iter().enumerate() {
            let child_start = start + index as f32 * step;
            let child_end = child_start + step;
            let mid = (child_start + child_end) / 2.0;
            let inner_radius = (generation as f32 - 1.0) * ring_gap;
            let outer_radius = generation as f32 * ring_gap;
            let mid_radius = (inner_radius + outer_radius) / 2.0;
            let x = mid.cos() * mid_radius;
            let y = -mid.sin() * mid_radius;
            nodes.push(ChartNode {
                person: child.id.clone(),
                x: x - 46.0,
                y: y - 16.0,
                w: 92.0,
                h: 32.0,
                generation: generation as i32,
                is_root: false,
                partner: None,
                angle: Some((child_start, child_end)),
                radius: Some((inner_radius, outer_radius)),
            });
            edges.push(ChartEdge {
                from: node.id.clone(),
                to: child.id.clone(),
                kind: EdgeKind::ParentChild,
            });
            walk(
                child,
                generation + 1,
                child_start,
                child_end,
                ring_gap,
                nodes,
                edges,
            );
        }
    }

    // A half fan above the root, from 180° to 0°.
    walk(
        &tree,
        1,
        std::f32::consts::PI,
        0.0,
        ring_gap,
        &mut nodes,
        &mut edges,
    );

    let _ = max_radius;
    ChartLayout {
        nodes,
        edges,
        ..ChartLayout::default()
    }
}

/// A short label for a chart node, with fallback for unnamed people.
pub fn node_label(project: &Project, id: &str) -> String {
    project
        .person(id)
        .map(|p| p.display_name())
        .unwrap_or_else(|| "(missing person)".to_string())
}

/// The partner shown next to a descendant node, when any.
pub fn partner_label(project: &Project, id: Option<&str>) -> String {
    id.and_then(|id| project.person(id))
        .map(|p| p.display_name())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::person::{Name, Sex};

    fn family() -> Project {
        let mut p = Project::new("Charts");
        let a = p.create_person(Name::new("Root", "Person"), Sex::Male);
        let b = p.create_person(Name::new("Parent", "One"), Sex::Male);
        let c = p.create_person(Name::new("Parent", "Two"), Sex::Female);
        let d = p.create_person(Name::new("Child", "One"), Sex::Female);
        p.ensure_union(&a, &d);
        p.add_parent(&a, &b, crate::project::ParentKind::Biological);
        p.add_parent(&a, &c, crate::project::ParentKind::Biological);
        p.set_home(Some(&a));
        p
    }

    #[test]
    fn layouts_have_a_root_and_edges() {
        let p = family();
        for kind in ChartKind::ALL {
            let layout = ChartLayout::build(&p, kind, &ChartOptions::default());
            assert!(!layout.nodes.is_empty(), "{kind:?}");
            assert!(layout.nodes.iter().any(|n| n.is_root), "{kind:?}");
        }
    }

    #[test]
    fn depth_is_respected() {
        let p = family();
        let layout = ChartLayout::build(
            &p,
            ChartKind::Pedigree,
            &ChartOptions {
                root: None,
                depth: 1,
            },
        );
        assert_eq!(layout.nodes.len(), 3);
    }
}
