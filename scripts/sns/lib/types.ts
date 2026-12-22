export interface EnglishDraft {
  title: string;
  tags: string[];
  body_markdown: string;
  source_url?: string;
}

/** A Qiita or TabNews article; TabNews has no tag system. */
export interface ArticleDraft {
  title: string;
  body: string;
  tags?: string[];
  source_url: string;
}

// Bluesky is a micro-post (<=300 graphemes) that announces a dev.to article;
// the link itself is carried by an attached external embed card, not the text.
export interface BlueskyPost {
  text: string;
}

export interface SkipPayload {
  skip: true;
  reason: string;
}
